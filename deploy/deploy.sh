#!/usr/bin/env bash
# ==============================================================================
# deploy.sh — Production Deployment Script for prateeq-tui on Oracle Cloud VPS
# ==============================================================================
set -euo pipefail

REMOTE_HOST="${DEPLOY_HOST:-130.210.35.134}"
REMOTE_USER="${DEPLOY_USER:-ubuntu}"
TARGET_DIR="/opt/prateeq-tui"
SERVICE_NAME="prateeq-tui.service"

echo "=== [1/4] Building release binary for Linux x86_64 ==="
if command -v cross &> /dev/null; then
    cross build --release --target x86_64-unknown-linux-gnu
    BINARY_PATH="target/x86_64-unknown-linux-gnu/release/prateeq-tui"
elif command -v cargo &> /dev/null; then
    cargo build --release --target x86_64-unknown-linux-gnu
    BINARY_PATH="target/x86_64-unknown-linux-gnu/release/prateeq-tui"
else
    echo "Error: neither cross nor cargo found on PATH" >&2
    exit 1
fi

echo "=== [2/4] Uploading binary and assets to ${REMOTE_HOST} ==="
ssh "${REMOTE_USER}@${REMOTE_HOST}" "sudo mkdir -p ${TARGET_DIR}/assets && sudo chown -R ${REMOTE_USER}:${REMOTE_USER} ${TARGET_DIR}"
scp "${BINARY_PATH}" "${REMOTE_USER}@${REMOTE_HOST}:${TARGET_DIR}/prateeq-tui"
scp -r assets/* "${REMOTE_USER}@${REMOTE_HOST}:${TARGET_DIR}/assets/"
scp deploy/prateeq-tui.service "${REMOTE_USER}@${REMOTE_HOST}:/tmp/${SERVICE_NAME}"

echo "=== [3/4] Installing systemd service and configuring permissions ==="
ssh "${REMOTE_USER}@${REMOTE_HOST}" bash << 'EOF'
sudo id -u prateeq-tui &>/dev/null || sudo useradd -r -s /bin/false prateeq-tui
sudo chown -R prateeq-tui:prateeq-tui /opt/prateeq-tui
sudo chmod 755 /opt/prateeq-tui/prateeq-tui
sudo mv /tmp/prateeq-tui.service /etc/systemd/system/prateeq-tui.service
sudo systemctl daemon-reload
sudo systemctl enable prateeq-tui.service
sudo systemctl restart prateeq-tui.service
EOF

echo "=== [4/4] Verifying daemon health ==="
ssh "${REMOTE_USER}@${REMOTE_HOST}" "sudo systemctl status prateeq-tui.service --no-pager"

echo "✓ Deployment complete! Test with: ssh -p 2200 ${REMOTE_HOST}"
