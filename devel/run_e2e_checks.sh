# Shared runner for the manifest-backed staged Ferrum end-to-end checks.

set -euo pipefail

run_e2e() {
	local label="$1"
	shift
	printf '\n=== %s ===\n' "$label"
	"$@"
}

require_local_runtime() {
	if ! python3 "$LOCAL_RUNTIME_RECEIPT" validate --runtime-root "$LOCAL_PYTHON_ROOT"; then
		printf 'local E2E error: the staged Ferrum runtime is missing, stale, or modified.\n' >&2
		printf 'Run ./build.sh before this local E2E runner.\n' >&2
		exit 1
	fi
}

run_manifest_checks() {
	local label script mode extra
	exec 3<"${E2E_MANIFEST}"
	while IFS=$'\t' read -r label script mode extra <&3; do
		case "$label" in ''|'#'*) continue ;; esac
		if [[ -n "${extra}" || -z "${script}" || -z "${mode}" ]]; then
			printf 'local E2E error: malformed manifest row for %s\n' "${label}" >&2
			exec 3<&-
			return 1
		fi
		case "$mode" in
			cli) run_e2e "$label" python3 "$E2E_DIRECTORY/$script" --ferrum "$LOCAL_CLI" ;;
			qt) run_e2e "$label" python3 "$E2E_DIRECTORY/$script" ;;
			*) printf 'local E2E error: unsupported check mode %s\n' "$mode" >&2; exec 3<&-; return 1 ;;
		esac
	done
	exec 3<&-
}
