# miniexiv-sys

Low-level Rust FFI bindings for the **MiniExiv** C library.

This crate provides raw, unsafe bindings generated with `bindgen` and is intended
for developers who need direct access to the MiniExiv C API.

For a safe and idiomatic Rust interface, use the **miniexiv** crate instead.

## Requirements

`miniexiv-sys` depends on the native **MiniExiv** library.

Before building, install MiniExiv and ensure that `pkg-config` can locate it.

Installation instructions:

https://github.com/PixiMoon/miniexiv

## License

GPL-2.0-or-later