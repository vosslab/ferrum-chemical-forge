# Load Ferrum's local Python environment with: source source_me.sh && python3 ...
if [ -z "${BASH_VERSION:-}" ]; then
	printf 'Source source_me.sh from Bash.\n' >&2
	return 1
fi

# Preserve caller entries across shell setup, which can clear PYTHONPATH.
IFS=: read -r -a _ferrum_caller_paths <<< "${PYTHONPATH-}"
if [[ -r ~/.bashrc ]]; then
	source ~/.bashrc
fi
export PYTHONUNBUFFERED=1
export PYTHONDONTWRITEBYTECODE=1

# Keep local imports first, including when the test runners source this twice.
_ferrum_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)" || return 1
_ferrum_runtime="$_ferrum_root/build/runtime/python"
_ferrum_qt="$_ferrum_root/packages/ferrum-chem-qt.app"
export PYTHONPATH="$_ferrum_qt:$_ferrum_runtime"
for _ferrum_entry in "${_ferrum_caller_paths[@]-}"; do
	case "$_ferrum_entry" in
		""|"$_ferrum_qt"|"$_ferrum_runtime") continue ;;
	esac
	PYTHONPATH+=":$_ferrum_entry"
done
unset _ferrum_entry _ferrum_caller_paths _ferrum_qt

python3 "$_ferrum_root/packages/ferrum-rust/local_runtime_receipt.py" check-python \
	--runtime-root "$_ferrum_runtime" || return 1
unset _ferrum_root _ferrum_runtime
