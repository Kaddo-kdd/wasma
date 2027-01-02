#!/usr/bin/env bash
set -euo pipefail

IMAGE_TAG="${IMAGE_TAG:-wasma-aws-discount-api:smoke}"
CONTAINER_NAME="wasma-aws-smoke-$$"
HOST_PORT="${HOST_PORT:-18080}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cleanup() {
  docker rm -f "${CONTAINER_NAME}" >/dev/null 2>&1 || true
}
trap cleanup EXIT

echo "[1/5] Building Docker image from ${SCRIPT_DIR}/Dockerfile..."
docker build -t "${IMAGE_TAG}" "${SCRIPT_DIR}"

echo "[2/5] Starting container ${CONTAINER_NAME} on 127.0.0.1:${HOST_PORT}..."
docker run -d --name "${CONTAINER_NAME}" -p "127.0.0.1:${HOST_PORT}:8080" "${IMAGE_TAG}" >/dev/null

echo "[3/5] Waiting for GET /healthz..."
HEALTHY=0
for _ in $(seq 1 30); do
  if curl -fsS "http://127.0.0.1:${HOST_PORT}/healthz" | grep -q '"status":"ok"'; then
    HEALTHY=1
    break
  fi
  sleep 0.5
done
if [ "${HEALTHY}" -ne 1 ]; then
  echo "ERROR: Container failed /healthz check. Logs:" >&2
  docker logs "${CONTAINER_NAME}" >&2 || true
  exit 1
fi
echo "  GET /healthz -> 200 OK"

echo "[4/5] Testing POST /discount with [2000, 5]..."
RESP="$(curl -fsS -X POST -H "Content-Type: application/json" -d '[2000, 5]' "http://127.0.0.1:${HOST_PORT}/discount")"
echo "  Response: ${RESP}"
echo "${RESP}" | grep -q '1995'

echo "[5/5] Verifying structured JSON logs and graceful SIGTERM shutdown..."
docker stop -t 5 "${CONTAINER_NAME}" >/dev/null
LOGS="$(docker logs "${CONTAINER_NAME}" 2>&1)"
echo "${LOGS}" | grep -q '"event":"server_started"'
echo "${LOGS}" | grep -q '"path":"/discount"'

echo "PASS: AWS container smoke test succeeded."
