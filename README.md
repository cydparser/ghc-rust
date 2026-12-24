# Motivation

This project exists to satisfy two desires: 1) undertand the _GHC_ RTS 2) practice _Rust_.

# Organization

## [build-utils](build-utils/src/lib.rs)

Contains utilities for linking to the _C_ _GHC_ RTS. See the _GhcConfig_ documentation for
instructions on setting the location of the _C_ lib.

## [rts-sys](./rts-sys)

_Rust_ FFI bindings to the _C_ library.

## [symbol-consumers](generate/symbol-consumers)

Uses regular expressions to find _C_ symbols used in _GHC_ outside of the RTS. These are the symbols
that must be public. Creates [symbols/src/lib.rs](generate/symbols/src/lib.rs) for use by other
tools.

### [consumers](generate/consumers)

Defines the _consumers_/contexts where symbols are used. It is useful to know whether a symbol is
only used in the _GHC_ testsuite.

## [ffi](generate/ffi)

Uses _bindgen_ bindings to generate _Rust_ modules and tests. My initial plan was to use only this
and to translate the RTS one function at a time.

## [format](generate/format/src/lib.rs)

Adds vertical whitespace to _Rust_ modules. This is needed because _prettyplease_ is used to format
the code after transforming it with _syn_, and _prettyplease_ does not insert blank lines. _rustfmt_
has an experimental feature, _blank_lines_lower_bound_, but the output contained excessive blank
lines.

## [headers](generate/headers/src/main.rs)

Generates _C_ headers using _cbindgen_.

## [refactor](generate/refactor)

Contains binaries for refactoring:
- [reorganize](generate/refactor/src/bin/reorganize.rs) for cleaning up after _c2rust_
- [refactor](generate/refactor/src/bin/refactor.rs) for source transformations using _syn_
