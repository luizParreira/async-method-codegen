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
