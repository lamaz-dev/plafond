# tiny_http 0.12.0, patched for Plafond

Copy of tiny_http 0.12.0 from crates.io (MIT OR Apache-2.0, see LICENSE-MIT and LICENSE-APACHE), used through
`[patch.crates-io]` in `cli/Cargo.toml`. One change, in `src/util/equal_reader.rs` (`Drop`): the buffer used to
skip an unread body is capped at 8 KiB instead of the whole declared size. Without it, one request declaring a
huge body and then closing the connection made the allocation abort the console or gateway process
(finding P1b, `spec/red-team/intrusion-console-2026-11-29.md`). Benches, examples and tests of the original
crate are not copied. Remove this copy once an upstream release contains the fix.
