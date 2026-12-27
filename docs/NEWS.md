# News

Ferrum has no published release. The local Rust workspace currently identifies
development work as `26.12.0`. It is not a consumer release or an upgrade target.

## Unreleased local development work

### Highlights

- Editable Haworth, Fischer, and chair carbohydrate drawings now share Rust
  graph, layout, CDML, and SVG paths.
- Mapped coordinates support the PIP2 cleavage example and preserve its
  revision and stereochemistry checks through local document APIs.
- Reaction animation now uses the local `ferrum-reaction-v2` contract for
  validated source references, deterministic sampling, stills, and looping
  WebP output.
- Static exports can add typed atom and bond highlights without changing
  molecular chemistry. Whole-artifact requests refuse incomplete render plans,
  while the editor keeps partial observations available.

The local wheel passed an isolated CPython 3.12 build and import check. It is
development evidence, not a distributed consumer artifact.
