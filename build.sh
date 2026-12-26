#!/usr/bin/env bash
# Build Ferrum's private, immutable local program and select it atomically.

set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1

readonly REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly BUILD_ROOT="${REPO_ROOT}/build"
readonly RUST_ROOT="${REPO_ROOT}/packages/ferrum-rust"
readonly BUILD_HELPER_ROOT="${RUST_ROOT}/build_support"
readonly BUILD_LOCK_PATH="${BUILD_ROOT}/.build.lock"

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
	[[ "$#" == 1 ]] || { printf 'build error: expected no arguments\n' >&2; exit 2; }
	cat <<'USAGE'
Usage: ./build.sh

Builds the local Ferrum program under build/. It creates the Rust CLI, Qt
launcher, and local ferrum_chem extension. It neither publishes nor installs.
USAGE
	exit 0
fi
[[ "$#" == 0 ]] || { printf 'build error: expected no arguments\n' >&2; exit 2; }
mkdir -p "${BUILD_ROOT}"
: >>"${BUILD_LOCK_PATH}"
exec /usr/bin/perl -e '
	use Fcntl qw(:flock F_SETFD FD_CLOEXEC);
	open my $lock, ">>", shift @ARGV or die "build error: cannot open the local build lock: $!\n";
	flock($lock, LOCK_EX | LOCK_NB)
		or die "build error: another ./build.sh invocation owns the local build; wait for it to finish\n";
	fcntl($lock, F_SETFD, FD_CLOEXEC) or die "build error: cannot isolate the local build lock: $!\n";
	my $child = fork; defined $child or die "build error: cannot enter the locked local build lifecycle: $!\n";
	if ($child == 0) { exec @ARGV or die "build error: cannot enter the locked local build lifecycle: $!\n"; }
	$SIG{INT} = $SIG{TERM} = $SIG{HUP} = sub { kill "TERM", $child; exit 1; };
	waitpid($child, 0); my $status = $?;
	exit($status & 127 ? 128 + ($status & 127) : $status >> 8);
' "${BUILD_LOCK_PATH}" /usr/bin/env bash "${BUILD_HELPER_ROOT}/local_build_runner.sh" "${REPO_ROOT}"
