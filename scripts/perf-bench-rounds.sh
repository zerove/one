#!/usr/bin/env bash
set -euo pipefail

# 多轮运行 perf-bench.sh 并输出中位数汇总（同口径 A/B 记录用）。
# 用法：
#   ROUNDS=3 AUTH_ENABLED=0 BIN=./target/release/server CONCURRENCIES='1 8 32 128 256' REQUESTS=300 \
#     OUT_CSV=/tmp/opencode/perf-auth0.csv ./scripts/perf-bench-rounds.sh

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROUNDS="${ROUNDS:-3}"
OUT_CSV="${OUT_CSV:-/tmp/opencode/perf-bench.csv}"
BASE_OUT="${OUT_CSV%.csv}"
TMP_DIR="${TMP_DIR:-/tmp/opencode}"
mkdir -p "$TMP_DIR"

META_FILE="${BASE_OUT}-meta.txt"
{
  echo "date=$(date -Iseconds)"
  echo "git_sha=$(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
  echo "bin=${BIN:-./target/release/server}"
  echo "auth_enabled=${AUTH_ENABLED:-0}"
  echo "concurrencies=${CONCURRENCIES:-1 8 32}"
  echo "requests=${REQUESTS:-400}"
  echo "rounds=${ROUNDS}"
  echo "loadavg=$(cat /proc/loadavg 2>/dev/null || uptime)"
} > "$META_FILE"

for i in $(seq 1 "$ROUNDS"); do
  echo "===ROUND $i/$ROUNDS==="
  OUT_CSV="${BASE_OUT}-r${i}.csv" "$DIR/perf-bench.sh" | tee "${BASE_OUT}-r${i}.log"
done

BASE_OUT="$BASE_OUT" OUT_CSV="$OUT_CSV" META_FILE="$META_FILE" python3 - <<'PY'
import csv, glob, os, statistics
base=os.environ['BASE_OUT']
paths=sorted(glob.glob(base+'-r*.csv'))
if not paths:
    raise SystemExit('no round csv files found')
rows=[]
for p in paths:
    for r in csv.DictReader(open(p)):
        r['c']=int(r['c']); r['n']=int(r['n'])
        for k in ['rps','p50_ms','p95_ms','p99_ms']: r[k]=float(r[k])
        rows.append(r)
groups={}
for r in rows:
    groups.setdefault((r['path'],r['c'],r['n']),[]).append(r)
out=[]
for (path,c,n), rs in sorted(groups.items(), key=lambda x:(x[0][0],x[0][1])):
    out.append({'path':path,'c':c,'n':n,
        'rps':round(statistics.median([x['rps'] for x in rs]),2),
        'p50_ms':round(statistics.median([x['p50_ms'] for x in rs]),2),
        'p95_ms':round(statistics.median([x['p95_ms'] for x in rs]),2),
        'p99_ms':round(statistics.median([x['p99_ms'] for x in rs]),2),
        'rounds':len(rs)})
out_csv=os.environ['OUT_CSV']
with open(out_csv,'w',newline='') as f:
    w=csv.DictWriter(f, fieldnames=list(out[0].keys()))
    w.writeheader(); w.writerows(out)
md_path=os.environ['BASE_OUT']+'-summary.md'
with open(md_path,'w') as f:
    f.write('| path | c | n | rps | p50 | p95 | p99 | rounds |\n')
    f.write('|---|---:|---:|---:|---:|---:|---:|---:|\n')
    for r in out:
        f.write(f"| {r['path']} | {r['c']} | {r['n']} | {r['rps']} | {r['p50_ms']}ms | {r['p95_ms']}ms | {r['p99_ms']}ms | {r['rounds']} |\n")
print('meta='+os.environ['META_FILE'])
print('median_csv='+out_csv)
print('summary_md='+md_path)
for r in out:
    print(f"{r['path']}\tc={r['c']}\tn={r['n']}\trps={r['rps']}\tp50={r['p50_ms']}ms\tp95={r['p95_ms']}ms\tp99={r['p99_ms']}ms\trounds={r['rounds']}")
PY
