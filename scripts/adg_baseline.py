#!/usr/bin/env python3
"""ADG baseline diff：已有 findings 可冻结，但 ERROR 与新增 findings 必须修复。

只使用 Python 标准库。fingerprint 不包含行号 / 列号，避免无关代码移动造成噪声；
按文件 + rule + severity 统计数量，新增数量会失败，减少数量会报告改善。
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from collections import Counter
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_BASELINE = ROOT / ".adg-baseline" / "ui-components.json"
VERSION = 1

FindingKey = tuple[str, str, str]


def relpath(file_name: str) -> str:
    """返回相对 repo root 的 POSIX 路径。"""
    path = Path(file_name)
    if not path.is_absolute():
        path = ROOT / path
    try:
        return path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return os.path.relpath(path, ROOT).replace(os.sep, "/")


def finding_key(issue: dict[str, Any]) -> FindingKey:
    return (
        relpath(str(issue.get("file", ""))),
        str(issue.get("rule_id", "unknown")),
        str(issue.get("severity", "unknown")),
    )


def run_adg(scope: str) -> list[dict[str, Any]]:
    adg = os.environ.get("ADG", "adg")
    if shutil.which(adg) is None:
        raise RuntimeError(f"找不到 `{adg}`；请先修复 ADG CLI / PATH")

    proc = subprocess.run(
        [adg, "check", scope, "--json"],
        cwd=ROOT,
        env=os.environ.copy(),
        text=True,
        capture_output=True,
        check=False,
    )
    if not proc.stdout.strip():
        if proc.stderr.strip():
            sys.stderr.write(proc.stderr)
        raise RuntimeError(f"ADG 没有输出 JSON；exit={proc.returncode}")

    try:
        payload = json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        if proc.stderr.strip():
            sys.stderr.write(proc.stderr)
        raise RuntimeError(f"无法解析 ADG JSON：{exc}") from exc

    issues = payload.get("issues", [])
    if not isinstance(issues, list):
        raise RuntimeError("ADG JSON `issues` 字段不是数组")
    return issues


def counts(issues: list[dict[str, Any]], *, include_errors: bool) -> Counter[FindingKey]:
    return Counter(
        finding_key(issue)
        for issue in issues
        if include_errors or issue.get("severity") != "error"
    )


def load_baseline(path: Path) -> Counter[FindingKey]:
    if not path.exists():
        raise RuntimeError(f"baseline 不存在：{path}")
    payload = json.loads(path.read_text(encoding="utf-8"))
    if payload.get("version") != VERSION:
        raise RuntimeError(f"不支持的 baseline version：{payload.get('version')}")

    result: Counter[FindingKey] = Counter()
    for item in payload.get("counts", []):
        key = (str(item["file"]), str(item["rule_id"]), str(item["severity"]))
        result[key] = int(item["count"])
    return result


def baseline_payload(scope: str, current: Counter[FindingKey]) -> dict[str, Any]:
    return {
        "version": VERSION,
        "scope": scope,
        "note": "已存在 findings baseline；ERROR 永不入 baseline。请逐步减少，不要增加。",
        "counts": [
            {"file": file, "rule_id": rule, "severity": severity, "count": count}
            for (file, rule, severity), count in sorted(current.items())
        ],
    }


def print_counts(title: str, values: Counter[FindingKey], *, sign: str = "+") -> None:
    if not values:
        return
    print(title)
    for (file, rule, severity), count in sorted(values.items()):
        print(f"  {sign}{count} {file} [{severity}/{rule}]")


def snapshot(scope: str, baseline: Path) -> int:
    issues = run_adg(scope)
    errors = [issue for issue in issues if issue.get("severity") == "error"]
    if errors:
        print(f"拒绝 snapshot：仍有 {len(errors)} 个 ERROR；ERROR 永不写入 baseline。", file=sys.stderr)
        for issue in errors[:20]:
            print(
                f"- {relpath(str(issue.get('file', '')))}:"
                f"{issue.get('line', '?')} [{issue.get('rule_id', 'unknown')}] "
                f"{issue.get('message', '')}",
                file=sys.stderr,
            )
        return 1

    current = counts(issues, include_errors=False)
    # 棘轮保护：已有 baseline 时，current 总数超过既有基线总数即拒绝写入，
    # 防止误运行 snapshot 时把新增 findings 扩大写入基线。基线只减不增。
    if baseline.exists():
        previous = load_baseline(baseline)
        current_total = sum(current.values())
        previous_total = sum(previous.values())
        if current_total > previous_total:
            print(
                f"拒绝 snapshot：current findings 总数 {current_total} 超过既有 baseline 总数 "
                f"{previous_total}；基线只减不增，禁止通过 snapshot 扩大基线。请先修复新增 findings。",
                file=sys.stderr,
            )
            return 1

    baseline.parent.mkdir(parents=True, exist_ok=True)
    baseline.write_text(
        json.dumps(baseline_payload(scope, current), ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )
    print(f"已写入 baseline：{baseline}")
    print(f"frozen findings={sum(current.values())}; ERROR=0; scope={scope}")
    return 0


def check(scope: str, baseline: Path) -> int:
    issues = run_adg(scope)
    errors = [issue for issue in issues if issue.get("severity") == "error"]
    current = counts(issues, include_errors=False)
    previous = load_baseline(baseline)

    extra = current - previous
    reduced = previous - current

    total = len(issues)
    print(f"ADG scope={scope}")
    print(f"current={total}; ERROR={len(errors)}; baseline_findings={sum(previous.values())}")

    print_counts("改善（已比 baseline 减少）：", reduced, sign="-")

    failed = False
    if errors:
        failed = True
        print(f"\n必须修复：{len(errors)} 个 ERROR（ERROR 不受 baseline 豁免）", file=sys.stderr)
        for issue in errors[:50]:
            print(
                f"- {relpath(str(issue.get('file', '')))}:"
                f"{issue.get('line', '?')}:{issue.get('column', '?')} "
                f"[{issue.get('rule_id', 'unknown')}] {issue.get('message', '')}",
                file=sys.stderr,
            )

    if extra:
        failed = True
        print("\n必须处理：新增 findings（不要扩大 baseline 来掩盖）", file=sys.stderr)
        for (file, rule, severity), count in sorted(extra.items()):
            print(f"  +{count} {file} [{severity}/{rule}]", file=sys.stderr)

    if not failed:
        print("OK：没有 ERROR，也没有超过 baseline 的新 findings。")
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="ADG baseline diff（不隐藏 ERROR / 新 findings）")
    parser.add_argument("mode", choices=["check", "snapshot"])
    parser.add_argument("scope", help="ADG check 的文件或目录，例如 crates/ui-components")
    parser.add_argument("--baseline", type=Path, default=DEFAULT_BASELINE, help="baseline JSON 路径")
    args = parser.parse_args(argv)

    baseline = args.baseline if args.baseline.is_absolute() else ROOT / args.baseline
    try:
        if args.mode == "snapshot":
            return snapshot(args.scope, baseline)
        return check(args.scope, baseline)
    except (RuntimeError, OSError, json.JSONDecodeError) as exc:
        print(f"ADG baseline 失败：{exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
