# Launcher generation for one private local-program candidate.

write_gui_launcher() {
	(
		cd "${RUST_ROOT}"
		python3 -m engine_lib.local_runtime_launcher \
			--write-gui --launcher-path "${CANDIDATE_GUI}.program"
	)
	write_runtime_lease_launcher "${CANDIDATE_GUI}" "ferrum-qt.program"
}

write_runtime_lease_launcher() {
	local launcher_path="$1"
	local program_name="$2"

	cat >"${launcher_path}" <<EOF
#!/usr/bin/env bash
# Hold this immutable program root's shared runtime lease through exec.

set -euo pipefail

readonly PROGRAM_ROOT="\$(cd -P "\$(dirname "\${BASH_SOURCE[0]}")" && cd -P .. && pwd -P)"
readonly RUNTIME_LEASE="\${PROGRAM_ROOT}/.ferrum-runtime.lease"
readonly PROGRAM_EXECUTABLE="\${PROGRAM_ROOT}/bin/${program_name}"

[[ -f "\${RUNTIME_LEASE}" ]] || {
	printf 'ferrum local runtime lease is missing: %s\\n' "\${RUNTIME_LEASE}" >&2
	exit 1
}
[[ -x "\${PROGRAM_EXECUTABLE}" ]] || {
	printf 'ferrum local program executable is missing: %s\\n' "\${PROGRAM_EXECUTABLE}" >&2
	exit 1
}

# Perl retains this descriptor across exec after FD_CLOEXEC is cleared.
exec /usr/bin/perl -e '
	use Fcntl qw(:flock F_SETFD);
	open my \$lease, "<", shift or die "ferrum local runtime lease cannot open: \$!\\n";
	flock(\$lease, LOCK_SH) or die "ferrum local runtime lease cannot lock: \$!\\n";
	fcntl(\$lease, F_SETFD, 0) or die "ferrum local runtime lease cannot clear close-on-exec: \$!\\n";
	exec { \$ARGV[0] } @ARGV;
	die "ferrum local program cannot exec: \$!\\n";
' "\${RUNTIME_LEASE}" "\${PROGRAM_EXECUTABLE}" "\$@"
EOF
	chmod 755 "${launcher_path}"
}
