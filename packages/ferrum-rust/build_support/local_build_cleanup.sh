# Cleanup of unreachable immutable local-program roots.

program_root_lease_is_exclusive() {
	/usr/bin/perl -e '
		use Errno qw(EAGAIN EWOULDBLOCK);
		use Fcntl qw(:flock);
		open my $lease, "<", shift @ARGV or exit 2;
		flock($lease, LOCK_EX | LOCK_NB) or exit($! == EAGAIN || $! == EWOULDBLOCK ? 1 : 2);
	' "${1}/.ferrum-runtime.lease"
}

cleanup_inactive_program_root() {
	local program_root="$1"
	local runtime_lease="${program_root}/.ferrum-runtime.lease"
	local lease_status
	if [[ ! -f "${runtime_lease}" || -L "${runtime_lease}" || ! -r "${runtime_lease}" ]]; then
		printf 'Removing malformed local program without a readable regular runtime lease: %s\n' \
			"${program_root}" >&2
		rm -rf -- "${program_root}"
		return
	fi
	if program_root_lease_is_exclusive "${program_root}"; then
		rm -rf -- "${program_root}"
		return
	else
		lease_status="$?"
	fi
	if [[ "${lease_status}" == "1" ]]; then
		printf 'Retaining lease-held local program: %s\n' "${program_root}" >&2
		return
	fi
	printf 'Retaining indeterminate local program lease: %s\n' "${program_root}" >&2
}

cleanup_unreachable_programs() {
	local selected_program=""
	local retained_program
	if [[ -e "${CURRENT_PROGRAM}" || -L "${CURRENT_PROGRAM}" ]]; then
		[[ -d "${CURRENT_PROGRAM}" ]] || fail "current local program does not resolve to a directory: ${CURRENT_PROGRAM}"
		selected_program="$(cd "${CURRENT_PROGRAM}" && pwd -P)"
	fi
	for retained_program in "${PROGRAMS_ROOT}"/program-*; do
		[[ -d "${retained_program}" && ! -L "${retained_program}" ]] || continue
		[[ "$(cd "${retained_program}" && pwd -P)" == "${selected_program}" ]] && continue
		cleanup_inactive_program_root "${retained_program}"
	done
}

cleanup_inactive_programs() {
	local selected_program="$1"
	local retained_program
	for retained_program in "${PROGRAMS_ROOT}"/program-*; do
		[[ "${retained_program}" == "${selected_program}" ]] && continue
		[[ -d "${retained_program}" && ! -L "${retained_program}" ]] || continue
		cleanup_inactive_program_root "${retained_program}"
	done
}
