#!/usr/bin/env bash
set -euo pipefail

# 可复现性能基准脚本（同口径前后对比）。
# 用法示例：
#   AUTH_ENABLED=0 BASE_URL=http://127.0.0.1:31999 ./scripts/perf-bench.sh
#   AUTH_ENABLED=1 SEED_ADMIN_USERNAME=admin SEED_ADMIN_PASSWORD=Password123 ./scripts/perf-bench.sh
# 依赖：python3, curl。可选：已构建 ./target/release/server（否则自动构建）。

BASE_URL="${BASE_URL:-http://127.0.0.1:31999}"
DB_PATH="${DB_PATH:-/tmp/opencode/one-perf-bench.db}"
BIN="${BIN:-./target/release/server}"
AUTH_ENABLED="${AUTH_ENABLED:-0}"
SEED_ADMIN_USERNAME="${SEED_ADMIN_USERNAME:-admin}"
SEED_ADMIN_PASSWORD="${SEED_ADMIN_PASSWORD:-Password123}"
CONCURRENCIES="${CONCURRENCIES:-1 8 32}"
REQUESTS="${REQUESTS:-400}"
OUT_CSV="${OUT_CSV:-}"

mkdir -p /tmp/opencode
rm -f "$DB_PATH" "$DB_PATH-shm" "$DB_PATH-wal"

if [ ! -x "$BIN" ]; then
  echo "building release server..." >&2
  cargo build -p server --release >/tmp/opencode/one-perf-build.log 2>&1
fi

AUTH_ENABLED="$AUTH_ENABLED" \
SEED_ADMIN_USERNAME="$SEED_ADMIN_USERNAME" \
SEED_ADMIN_PASSWORD="$SEED_ADMIN_PASSWORD" \
DATABASE_PATH="$DB_PATH" \
BIND_ADDR="${BASE_URL#http://}" \
RUST_LOG=warn \
"$BIN" >/tmp/opencode/one-perf-bench.out 2>&1 &
PID=$!
cleanup() { kill "$PID" >/dev/null 2>&1 || true; }
trap cleanup EXIT

for i in $(seq 1 80); do
  if curl -sf "$BASE_URL/health" >/dev/null; then break; fi
  sleep 0.2
  if [ "$i" -eq 80 ]; then
    echo "server not ready" >&2
    tail -40 /tmp/opencode/one-perf-bench.out >&2 || true
    exit 1
  fi
done

BASE_URL="$BASE_URL" AUTH_ENABLED="$AUTH_ENABLED" \
SEED_ADMIN_USERNAME="$SEED_ADMIN_USERNAME" SEED_ADMIN_PASSWORD="$SEED_ADMIN_PASSWORD" \
CONCURRENCIES="$CONCURRENCIES" REQUESTS="$REQUESTS" OUT_CSV="$OUT_CSV" \
python3 - <<'PY'
import csv, json, os, time, threading, urllib.request
base=os.environ['BASE_URL']
auth=os.environ.get('AUTH_ENABLED','0')=='1'
concs=[int(x) for x in os.environ['CONCURRENCIES'].split() if x.strip()]
total=int(os.environ['REQUESTS'])
out_csv=os.environ.get('OUT_CSV') or ''
headers={'content-type':'application/json'}

def req(method,path,obj=None,token=None):
    h=dict(headers)
    if token: h['Authorization']='Bearer '+token
    data=None if obj is None else json.dumps(obj).encode()
    r=urllib.request.Request(base+path, data=data, headers=h, method=method)
    with urllib.request.urlopen(r, timeout=20) as resp:
        return resp.read()

token=None
if auth:
    login=json.loads(req('POST','/api/auth/login',{'username':os.environ['SEED_ADMIN_USERNAME'],'password':os.environ['SEED_ADMIN_PASSWORD']}))
    token=login['token']

for i in range(50):
    req('POST','/api/services',{"id":f"svc-{i}","name":f"Service {i}","category":"core" if i%2==0 else "edge","platforms":["web","linux"],"status":"healthy","latency_ms":10+i,"description":"d"}, token)
for i in range(200):
    req('POST','/api/tickets',{"service_id":f"svc-{i%50}","payload":f"ticket-{i}"}, token)

rows=[]
def bench(path):
    for _ in range(50):
        req('GET',path, token=token)
    for c in concs:
        lat=[]; lock=threading.Lock(); idx=[0]
        n=total if c>1 else min(total,200)
        def worker():
            while True:
                with lock:
                    i=idx[0]; idx[0]+=1
                if i>=n: return
                t0=time.perf_counter(); req('GET',path, token=token); dt=(time.perf_counter()-t0)*1000
                with lock: lat.append(dt)
        t0=time.perf_counter()
        ts=[threading.Thread(target=worker) for _ in range(c)]
        for t in ts: t.start()
        for t in ts: t.join()
        elapsed=time.perf_counter()-t0
        lat.sort()
        p=lambda q: lat[min(int(len(lat)*q), len(lat)-1)]
        row={"path":path,"c":c,"n":n,"rps":round(n/elapsed,2),"p50_ms":round(p(0.50),2),"p95_ms":round(p(0.95),2),"p99_ms":round(p(0.99),2)}
        rows.append(row)
        print(f"{path}\tc={c}\tn={n}\trps={row['rps']}\tp50={row['p50_ms']}ms\tp95={row['p95_ms']}ms\tp99={row['p99_ms']}ms")

for path in ['/health','/api/services?limit=20&offset=0','/api/tickets?limit=20&offset=0']:
    bench(path)

# 输出缓存指标快照（便于同口径记录）
try:
    m = req('GET','/metrics').decode()
    for line in m.splitlines():
        if line.startswith('one_') and ('cache_hits_total' in line or 'cache_misses_total' in line):
            if line.startswith('#'):
                continue
            print(line)
except Exception as e:
    print(f"metrics_snapshot_error={e}")

if out_csv:
    with open(out_csv,'w',newline='') as f:
        w=csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        w.writeheader(); w.writerows(rows)
    print(f"csv={out_csv}")
PY
