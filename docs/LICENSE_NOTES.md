# License Notes

AstroRAW-o-Matic is MIT licensed.

## Dependency licenses

| Dependency | License | Notes |
|------------|---------|-------|
| kamadak-exif | BSD-2-Clause | Pure Rust EXIF reader // MIT compatible |
| serde / serde_json | MIT/Apache-2.0 | Standard, fully compatible |
| clap | MIT/Apache-2.0 | Fully compatible |
| thiserror | MIT/Apache-2.0 | Fully compatible |
| anyhow | MIT/Apache-2.0 | Fully compatible |
| tracing | MIT | Fully compatible |
| chrono | MIT/Apache-2.0 | Fully compatible |
| walkdir | MIT/Unlicense | Fully compatible |
| rawler | **LGPL-2.1** | RAW pixel decoding // see below, open issue |

## LibRaw (planned)

LibRaw is dual-licensed LGPL 2.1 / CDDL 1.0.

### Impact on MIT distribution

LGPL allows dynamic linking without license propagation to the calling application. As long as we:

1. Link LibRaw **dynamically** (preferred), OR
2. Provide LibRaw source / object files so users can relink

...the MIT license on AstroRAW-o-Matic remains valid and distributable.

**Static linking LibRaw would require releasing AstroRAW-o-Matic under a license compatible with LGPL.**
We will default to dynamic linking and document this clearly in build instructions.

## rawler (in use) – ⚠️ open issue

AstroRAW-o-Matic uses [`rawler`](https://github.com/dnglab/dnglab) 0.6 for RAW pixel decoding.
**`rawler` is licensed LGPL-2.1, not MIT** (checked via `cargo metadata`, 2026-12-03).

Rust links crates statically, so `rawler` is compiled into every released binary (CLI and GUI).
For LGPL-2.1 that means users must be able to relink against a modified `rawler` – with a
statically linked Rust binary this is in practice only possible by providing the complete
source (which is the case: the repository is public) plus build instructions.

**To be decided by the maintainer** (no change made yet):

- keep `rawler` and document the LGPL obligations for binary releases (source link, build instructions, license text in the release), or
- relicense / dual-license AstroRAW-o-Matic compatibly, or
- replace `rawler` with an MIT/Apache-licensed decoder.

This is not legal advice – please verify before larger distribution.

## FITS libraries

`fitsio` / `cfitsio` bindings: cfitsio itself is BSD/NASA open-source license // compatible with MIT for distribution.

For the MVP we use our own minimal FITS writer, avoiding external C dependencies entirely.
