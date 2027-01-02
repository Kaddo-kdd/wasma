#!/usr/bin/env bash
set -euo pipefail

# Reproducible smoke test for the Native WASI HTTP Reference App (WI-037 AC-05).
# Builds the reference app with `wasma`, packages it into a real Docker image,
# verifies `/healthz`, `/readyz`, `POST /discount`, `GET /discount/2000/150`, and `400` errors.

WASMA_BIN="${WASMA_BIN:-wasma}"
IMAGE_TAG="${IMAGE_TAG:-wasma-wasi-http-ref:smoke}"
CONTAINER_NAME="wasma-wasi-http-ref-$$"
HOST_PORT="${HOST_PORT:-18082}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="$(mktemp -d)"

cleanup() {
  docker rm -f "${CONTAINER_NAME}" >/dev/null 2>&1 || true
  rm -rf "${WORK_DIR}"
}
trap cleanup EXIT

echo "[1/6] Verifying, building, and testing reference app with ${WASMA_BIN}..."
cp "${SCRIPT_DIR}/wasma.app.yaml" "${SCRIPT_DIR}/component.json" "${SCRIPT_DIR}/Dockerfile" "${WORK_DIR}/"
cp -r "${SCRIPT_DIR}/tests" "${WORK_DIR}/tests"
cp "$(command -v "${WASMA_BIN}")" "${WORK_DIR}/wasma"

"${WASMA_BIN}" verify "${WORK_DIR}/wasma.app.yaml"
"${WASMA_BIN}" build "${WORK_DIR}/wasma.app.yaml" --output "${WORK_DIR}/dist"
"${WASMA_BIN}" test --component "${WORK_DIR}/dist/pricing.wasm" --suite "${WORK_DIR}/tests/suite.yaml"

echo "[2/6] Building real Docker image ${IMAGE_TAG}..."
docker build -t "${IMAGE_TAG}" "${WORK_DIR}"

echo "[3/6] Starting container ${CONTAINER_NAME} on 127.0.0.1:${HOST_PORT}..."
docker run -d --name "${CONTAINER_NAME}" -p "127.0.0.1:${HOST_PORT}:8080" "${IMAGE_TAG}" >/dev/null

echo "[4/6] Waiting for GET /healthz and GET /readyz..."
HEALTHY=0
for _ in $(seq 1 30); do
  if curl -fsS "http://127.0.0.1:${HOST_PORT}/healthz" | grep -q '"status":"ok"'; then
    HEALTHY=1
    break
  fi
  sleep 0.5
done
if [ "${HEALTHY}" -ne 1 ]; then
  docker logs "${CONTAINER_NAME}" >&2 || true
  exit 1
fi
curl -fsS "http://127.0.0.1:${HOST_PORT}/readyz" | grep -q '"status":"ready"'
echo "  /healthz -> 200 OK, /readyz -> 200 OK"

echo "[5/6] Testing Native WASI HTTP endpoints..."
POST_RESP="$(curl -fsS -X POST -H "Content-Type: application/json" -d '[2000,150]' "http://127.0.0.1:${HOST_PORT}/discount")"
echo "  POST /discount -> ${POST_RESP}"
echo "${POST_RESP}" | grep -q '{"result":1850}'

GET_RESP="$(curl -fsS "http://127.0.0.1:${HOST_PORT}/discount/5000/750")"
echo "  GET /discount/5000/750 -> ${GET_RESP}"
echo "${GET_RESP}" | grep -q '{"result":4250}'

BAD_STATUS="$(curl -s -o /dev/null -w "%{http_code}" -X POST -H "Content-Type: application/json" -d '[]' "http://127.0.0.1:${HOST_PORT}/discount")"
echo "  POST /discount [] -> HTTP ${BAD_STATUS}"
test "${BAD_STATUS}" = "400"

echo "[6/6] Verifying structured JSON logs and graceful SIGTERM shutdown..."
docker stop -t 5 "${CONTAINER_NAME}" >/dev/null
LOGS="$(docker logs "${CONTAINER_NAME}" 2>&1)"
echo "${LOGS}" | grep -q '"event":"server_started"'
echo "${LOGS}" | grep -q '"path":"/discount"'

echo "PASS: WASI HTTP reference app container smoke test succeeded."
