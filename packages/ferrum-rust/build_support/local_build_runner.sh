# Private local-build lifecycle started only while build.sh holds its lock.

set -euo pipefail

[[ "$#" == 1 ]] || { printf 'build error: locked lifecycle needs its repository root\n' >&2; exit 2; }
[[ -d "$1" ]] || { printf 'build error: locked lifecycle needs an existing repository root\n' >&2; exit 2; }

readonly REQUESTED_REPO_ROOT="$(cd "$1" && pwd -P)"
readonly HELPER_REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd -P)"
[[ "${REQUESTED_REPO_ROOT}" == "${HELPER_REPO_ROOT}" ]] || {
	printf 'build error: locked lifecycle rejected a mismatched repository root\n' >&2
	exit 2
}

readonly REPO_ROOT="${HELPER_REPO_ROOT}"
readonly BUILD_ROOT="${REPO_ROOT}/build"
readonly RUST_ROOT="${REPO_ROOT}/packages/ferrum-rust"
readonly BUILD_HELPER_ROOT="${RUST_ROOT}/build_support"
readonly PROGRAMS_ROOT="${BUILD_ROOT}/programs"
readonly CURRENT_PROGRAM="${BUILD_ROOT}/current"
readonly STABLE_BIN_ROOT="${BUILD_ROOT}/bin"
readonly STABLE_RUNTIME_ROOT="${BUILD_ROOT}/runtime"
readonly LOCAL_PYTHON_ROOT="${CURRENT_PROGRAM}/runtime/python"
readonly LOCAL_CLI="${CURRENT_PROGRAM}/bin/ferrum"
readonly LOCAL_GUI="${CURRENT_PROGRAM}/bin/ferrum-qt"
readonly LOCAL_RUNTIME_RECEIPT="${RUST_ROOT}/local_runtime_receipt.py"
readonly OWNED_WHEEL_OUTPUT_ROOT="${REPO_ROOT}/output_native_wheel"
readonly CLEANABLE_BUILD_CARGO_TARGET="${BUILD_ROOT}/cargo-target"
readonly CLEANABLE_RUST_TARGET="${RUST_ROOT}/target"
readonly MAX_CHECKOUT_KIB=$((20 * 1024 * 1024))
readonly BUILD_LOCK_OWNER="${$}-${RANDOM}-${RANDOM}"
readonly CARGO_TARGET_DIR="${BUILD_ROOT}/.cargo-target-${BUILD_LOCK_OWNER}"
readonly LOCAL_BUILD_CANDIDATE="${PROGRAMS_ROOT}/.staging-${BUILD_LOCK_OWNER}"
readonly CURRENT_POINTER_STAGING="${BUILD_ROOT}/.current-next-${BUILD_LOCK_OWNER}"
readonly CANDIDATE_PYTHON_ROOT="${LOCAL_BUILD_CANDIDATE}/runtime/python"
readonly CANDIDATE_ADAPTER="${CANDIDATE_PYTHON_ROOT}/.dylibs/libferrum_chem.dylib"
readonly CANDIDATE_ENGINE_BUNDLE="${LOCAL_BUILD_CANDIDATE}/runtime/engine-v1"
readonly CANDIDATE_CLI="${LOCAL_BUILD_CANDIDATE}/bin/ferrum"
readonly CANDIDATE_GUI="${LOCAL_BUILD_CANDIDATE}/bin/ferrum-qt"
readonly CANDIDATE_RUNTIME_LEASE="${LOCAL_BUILD_CANDIDATE}/.ferrum-runtime.lease"

source "${BUILD_HELPER_ROOT}/local_build_common.sh"
source "${BUILD_HELPER_ROOT}/local_build_launchers.sh"
source "${BUILD_HELPER_ROOT}/local_build_cleanup.sh"
source "${BUILD_HELPER_ROOT}/local_build_lifecycle.sh"

trap finish_build EXIT
trap 'exit 1' INT TERM HUP
build_local_program
