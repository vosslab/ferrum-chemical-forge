#!/usr/bin/env bash
# Run the supported local end-to-end checks against the staged build.

set -euo pipefail

# Keep local E2E imports from writing __pycache__ directories.
export PYTHONDONTWRITEBYTECODE=1

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
readonly LOCAL_CLI="${REPO_ROOT}/build/bin/ferrum"
readonly LOCAL_PYTHON_ROOT="${REPO_ROOT}/build/runtime/python"
readonly LOCAL_RUNTIME_RECEIPT="${REPO_ROOT}/packages/ferrum-rust/local_runtime_receipt.py"
readonly E2E_DIRECTORY="${REPO_ROOT}/tests/e2e"
readonly E2E_MANIFEST="${E2E_DIRECTORY}/checks.tsv"
readonly KEYBOARD_E2E_DIR="$(mktemp -d /private/tmp/ferrum-keyboard-e2e.XXXXXX)"

trap 'rm -rf "${KEYBOARD_E2E_DIR}"' EXIT

# Keep E2E-only support imports as caller entries. source_me.sh retains them
# after its Qt-source and sealed-runtime roots without duplicating either root.
export PYTHONPATH="${PYTHONPATH:+${PYTHONPATH}:}${REPO_ROOT}/tests"
source "${REPO_ROOT}/source_me.sh"
export QT_QPA_PLATFORM=offscreen
source "${REPO_ROOT}/devel/run_e2e_checks.sh"

run_e2e "Ferrum aggregate source-owned runtime provenance E2E" \
	python3 "${REPO_ROOT}/tests/e2e/e2e_source_me_local_runtime.py" --current-environment
run_e2e "Ferrum local build cleanup E2E" \
	python3 "${REPO_ROOT}/tests/e2e/e2e_build_local_runtime_cleanup.py"
require_local_runtime

run_manifest_checks
printf '%s\n' \
	"<cdml xmlns='urn:ferrum:cdml'><molecule id='m'><atom id='a' name='C'><point x='10' y='20'/></atom></molecule></cdml>" \
	> "${KEYBOARD_E2E_DIR}/keyboard-workflow.cdml"
run_e2e "Ferrum Qt keyboard authoring and structural selection E2E" \
	python3 "${E2E_DIRECTORY}/e2e_keyboard_workflow.py" \
	--input "${KEYBOARD_E2E_DIR}/keyboard-workflow.cdml" \
	--output "${KEYBOARD_E2E_DIR}/keyboard-workflow-output.cdml"
