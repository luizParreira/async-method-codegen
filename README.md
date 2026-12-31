# async-method-codegen

```console
$ ./check.sh +nightly
rustc 1.103.0-nightly (86e1353db 2026-12-29)
awaits: declare function
awaits: define method
defines: define function
```

- `define`: the crate compiled the body.
- `declare`: the crate links to a body compiled in another crate.

## Copies of a generic method

Three crates call the same generic method. `two` and `three` also depend on `one`.

```console
$ ./generic-copies/check.sh +nightly
rustc 1.103.0-nightly (86e1353db 2026-12-29)
sync_method: 3
async_method: 1
$ RUSTFLAGS=-Zshare-generics=yes ./generic-copies/check.sh +nightly
rustc 1.103.0-nightly (86e1353db 2026-12-29)
sync_method: 1
async_method: 1
```

The numbers are the copies in the final binary. With https://github.com/rust-lang/rust/pull/168410, `async_method` has 3 copies, or 1 with `-Zshare-generics=yes`.
