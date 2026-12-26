# Candidate construction and atomic publication for the local Ferrum program.

build_local_program() {
	local extension_source local_extension python_executable
	python_executable="$(command -v python3)" || fail "CPython 3.12 is required on PATH"
	"${python_executable}" "${LOCAL_RUNTIME_RECEIPT}" check-python
	clean_noncurrent_owned_build_state
	initialize_program_topology
	cleanup_unreachable_programs
	cleanup_transient_build_state
	require_checkout_budget
	mkdir -p "${LOCAL_BUILD_CANDIDATE}/bin"
	: >"${CANDIDATE_RUNTIME_LEASE}"
	(
		cd "${RUST_ROOT}"
		env CARGO_TARGET_DIR="${CARGO_TARGET_DIR}" cargo build --locked --release --package ferrum-api
		env CARGO_TARGET_DIR="${CARGO_TARGET_DIR}" PYO3_PYTHON="${python_executable}" \
			PYO3_BUILD_EXTENSION_MODULE=1 cargo build --locked --release --package ferrum-api-python
	)
	extension_source="${CARGO_TARGET_DIR}/release/libferrum_chem.dylib"
	[[ -f "${extension_source}" ]] || fail "Cargo did not produce ${extension_source}"
	local_extension="$(python3 "${LOCAL_RUNTIME_RECEIPT}" extension-path --runtime-root "${CANDIDATE_PYTHON_ROOT}")"
	python3 "${RUST_ROOT}/local_engine_builder.py" --runtime-root "${CANDIDATE_PYTHON_ROOT}"
	[[ -f "${CANDIDATE_ADAPTER}" ]] || fail "local engine build did not produce ${CANDIDATE_ADAPTER}"
	[[ -f "${CANDIDATE_ENGINE_BUNDLE}/ferrum-engine-bundle-v1.json" ]] \
		|| fail "local engine build did not produce its sealed CLI bundle"
	install -m 755 "${CARGO_TARGET_DIR}/release/ferrum" "${CANDIDATE_CLI}.program"
	write_runtime_lease_launcher "${CANDIDATE_CLI}" "ferrum.program"
	install -m 755 "${extension_source}" "${local_extension}"
	write_gui_launcher
	python3 "${LOCAL_RUNTIME_RECEIPT}" write --runtime-root "${CANDIDATE_PYTHON_ROOT}"
	python3 "${LOCAL_RUNTIME_RECEIPT}" validate --runtime-root "${CANDIDATE_PYTHON_ROOT}"
	promote_local_program
	cleanup_transient_build_state
	require_checkout_budget
	printf 'Built local Ferrum program:\n  CLI: %s\n  GUI: %s\n  Python runtime: %s\n' \
		"${LOCAL_CLI}" "${LOCAL_GUI}" "${LOCAL_PYTHON_ROOT}"
}

promote_local_program() {
	local program_root="${PROGRAMS_ROOT}/program-${BUILD_LOCK_OWNER}"
	[[ ! -e "${program_root}" && ! -L "${program_root}" ]] || fail "local program root already exists: ${program_root}"
	mv "${LOCAL_BUILD_CANDIDATE}" "${program_root}"
	if [[ "${FERRUM_BUILD_KILL_AFTER_PROGRAM_RENAME:-}" == "1" ]]; then
		printf 'program-rename-ready\n' >&2
		while :; do sleep 1; done
	fi
	ln -s "programs/$(basename "${program_root}")" "${CURRENT_POINTER_STAGING}"
	[[ "${FERRUM_BUILD_FAIL_AFTER_POINTER_STAGE:-}" != "1" ]] || fail "injected interruption after current-pointer staging"
	/bin/mv -fh "${CURRENT_POINTER_STAGING}" "${CURRENT_PROGRAM}"
	cleanup_inactive_programs "${program_root}"
}
