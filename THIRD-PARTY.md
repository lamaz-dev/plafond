# Third-party components

Plafond is released under the ISC license (`LICENSE`). The binaries also include open-source
dependencies; the complete list with versions and licenses ships with every release as
`plafond-sbom.spdx.json` (SPDX), and the allowed licenses are enforced by `cli/deny.toml`
(`cargo deny check`, run on every push).

Notable licenses:
- **LGPL-3.0-only**: `malachite-base`, `malachite-nz` (arbitrary-precision integers), pulled in by the Kaspa
  node libraries (`kaspa-math`). Their source is available from crates.io; Plafond's own source is public,
  so the binaries can be rebuilt with a modified version of these libraries (`cd cli && cargo build --release`).
- **MPL-2.0**, **Unicode-3.0**, **CDLA-Permissive-2.0**, **BSL-1.0**, permissive licenses (MIT, Apache-2.0,
  BSD, ISC, Zlib, CC0, Unlicense, 0BSD): see the SBOM.
- **tiny_http 0.12.0** (MIT OR Apache-2.0): a patched copy lives in `cli/vendor/tiny_http` (one change, bounded
  buffer when skipping an unread request body; see its `PLAFOND-PATCH.md`). To be removed once an upstream release
  fixes it.
- Kaspa x402 test vectors: MIT, see `cli/vecteurs/kaspa-x402/PROVENANCE.md`.
- Font Space Grotesk (site): SIL Open Font License, `docs/assets/fonts/OFL.txt`.
