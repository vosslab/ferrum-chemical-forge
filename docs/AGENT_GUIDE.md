# Ferrum CLI and API for AI agents

Use the local CLI to generate a figure and the JSON interface to check
what Ferrum produced. Keep the editable CDML beside the exported image so
an educator can revise it in [Ferrum Qt](GUI_TOUR.md).

## Discover the installed capabilities

Run from a [built checkout](INSTALL.md). The first command identifies the
program, the second lists input and output formats, and the third prints
the machine-readable operation schema.

```bash
build/bin/ferrum --version
build/bin/ferrum formats --json
build/bin/ferrum protocol schema
```

Select a supported input and output pair from the catalog. For stereochemistry,
use the supplied isomeric structure or an explicit [sugar code](galleries/HAWORTH_GALLERY.md#find-a-sugar),
ring size, and anomer. Record those choices with the figure.

## Produce a checked figure

For a request such as "Make beta-D-glucopyranose for a slide and keep an
editable copy", choose fresh output names. Run each command after the
previous one succeeds.

```bash
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer beta --cdml -o beta.cdml
build/bin/ferrum validate beta.cdml --level typed --json
build/bin/ferrum inspect beta.cdml --json
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer beta -o beta.svg
```

Check that `outcome.report.valid` is true for validation. In the inspection
report, `outcome.report.molecules` should contain one molecule with
`atom_count` 12 and `bond_count` 12. Counts alone cannot distinguish anomers.
Compare the SVG with the upper-right drawing on the
[glucopyranose plate](galleries/HAWORTH_GALLERY.md#glucopyranose).

The projection command gives a tight SVG. After an editor change, render
the saved document to preserve the edits and page layout.

```bash
build/bin/ferrum render beta.cdml --output glucose.pdf
build/bin/ferrum render beta.cdml --output glucose.png
```

For a series, keep the static drawing standard consistent across files.
Use [matched coordinates](USAGE.md#matched-and-slide-scale-structures)
when the same atoms must stay in place. For moving bonds, use the
[reaction cookbook](REACTION_COOKBOOK.md) and the [reaction API](REACTION_API.md).

## Send a JSON operation

Send one UTF-8 request to `build/bin/ferrum protocol run -` on standard input.
Put source text in the request. This example converts ethanol from SMILES.

```json
{
  "schema": "ferrum-operation-request-v1",
  "request_id": "figure-1",
  "operation": {
    "kind": "chemistry.convert",
    "input": {"format": "smiles", "text": "CCO"},
    "output_format": "molblock_v2000"
  }
}
```

Expect the same `request_id`, `outcome.kind` equal to `chemistry.convert`,
`outcome.record_count` equal to 1, and a three-atom, two-bond V2000 record
in `outcome.text`. For just the molfile on standard output, use the direct CLI.

```bash
printf 'CCO\n' | build/bin/ferrum convert - --from smiles --to molblock_v2000
```

Python callers can pass the same serialized JSON string to
`ferrum_chem.execute_operation_v1` after sourcing `source_me.sh`.
See the [Python boundary](FERRUM_API_CONTRACT.md#python-boundary) for
schema access and exceptions.

## Handle results and failures

For `protocol run`, read the exit status, standard output, and standard error
separately. A nonzero exit can still carry a useful JSON response.

| Result | Next action |
| --- | --- |
| Exit 0 and `ferrum-operation-response-v1` | Match the request ID and outcome kind before consuming the result. |
| Exit 1 and `ferrum-operation-error-v1` | Use `error.category` to report the refusal. Preserve the input. |
| Exit 1 without an envelope | Check input encoding, request limits, and file access. Retain the diagnostic. |
| Exit 2 | Correct the invocation using the command's `--help`. |
| Exit 3 | Check whether the output was published before retrying. |

For document changes that require a revision and digest, read the
`document_fence` from a fresh `document.inspect` outcome. Keep it with the
same CDML snapshot. After a change, use the returned document and updated
fence or inspect again.

## Technical references

- [CLI usage](USAGE.md) and [file formats](FILE_FORMATS.md) describe conversion limits.
- [Operation contract](FERRUM_API_CONTRACT.md) defines payloads, error categories, and limits.
- [Code architecture](CODE_ARCHITECTURE.md) and [repository layout](FILE_STRUCTURE.md)
  locate the Rust, Python, and Qt components.
- [Security decisions](SECURITY_DECISIONS.md) explain parser and runtime boundaries.
