# Shared fixed-path setup and cleanup for the local Ferrum program build.

fail() {
	printf 'build error: %s\n' "$1" >&2
	exit 1
}

usage() {
	cat <<'USAGE'
Usage: ./build.sh

Builds the local Ferrum program under build/. It creates the Rust CLI, Qt
launcher, and local ferrum_chem extension. It neither publishes nor installs.
USAGE
}

cleanup_transient_build_state() {
	rm -rf -- "${CARGO_TARGET_DIR}" "${LOCAL_BUILD_CANDIDATE}" \
		"${CURRENT_POINTER_STAGING}"
}

clean_noncurrent_owned_build_state() {
	if [[ ! -L "${STABLE_BIN_ROOT}" ]]; then
		rm -rf -- "${STABLE_BIN_ROOT}"
	fi
	if [[ ! -L "${STABLE_RUNTIME_ROOT}" ]]; then
		rm -rf -- "${STABLE_RUNTIME_ROOT}"
	fi
	rm -rf -- "${OWNED_WHEEL_OUTPUT_ROOT}" "${CLEANABLE_BUILD_CARGO_TARGET}" \
		"${CLEANABLE_RUST_TARGET}" "${BUILD_ROOT}"/.cargo-target \
		"${BUILD_ROOT}"/.cargo-target-* "${BUILD_ROOT}"/.current-next-* \
		"${BUILD_ROOT}"/.ferrum-local-build-* "${BUILD_ROOT}"/.previous-local-build-* \
		"${PROGRAMS_ROOT}"/.staging-*
}

initialize_program_topology() {
	mkdir -p "${PROGRAMS_ROOT}"
	if [[ ! -e "${STABLE_BIN_ROOT}" && ! -L "${STABLE_BIN_ROOT}" ]]; then
		ln -s "current/bin" "${STABLE_BIN_ROOT}"
	fi
	if [[ ! -e "${STABLE_RUNTIME_ROOT}" && ! -L "${STABLE_RUNTIME_ROOT}" ]]; then
		ln -s "current/runtime" "${STABLE_RUNTIME_ROOT}"
	fi
	[[ -L "${STABLE_BIN_ROOT}" && "$(readlink "${STABLE_BIN_ROOT}")" == "current/bin" ]] \
		|| fail "local launcher root must resolve through ${CURRENT_PROGRAM}"
	[[ -L "${STABLE_RUNTIME_ROOT}" && "$(readlink "${STABLE_RUNTIME_ROOT}")" == "current/runtime" ]] \
		|| fail "local runtime root must resolve through ${CURRENT_PROGRAM}"
}

require_checkout_budget() {
	local size_kib category_kib category
	size_kib="$(du -sk "${REPO_ROOT}" | awk '{print $1}')"
	if (( size_kib <= MAX_CHECKOUT_KIB )); then
		return
	fi
	printf 'build error: checkout exceeds the 20 GiB build budget (%s).\n' \
		"$(du -sh "${REPO_ROOT}" | awk '{print $1}')" >&2
	printf 'Largest known build-owned categories after fixed-path cleanup:\n' >&2
	for category in "${BUILD_ROOT}" "${OWNED_WHEEL_OUTPUT_ROOT}" "${CLEANABLE_RUST_TARGET}"; do
		if [[ -e "${category}" ]]; then
			category_kib="$(du -sk "${category}" | awk '{print $1}')"
			printf '  %s: %s KiB\n' "${category}" "${category_kib}" >&2
		fi
	done
	printf 'The build cleans only its fixed owned paths; inspect other checkout content separately.\n' >&2
	exit 1
}

finish_build() {
	local status="$?"
	cleanup_transient_build_state || status=1
	exit "${status}"
}
