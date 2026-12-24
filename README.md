[![Automatic version updates](https://github.com/zopencommunity/gituiport/actions/workflows/bump.yml/badge.svg)](https://github.com/ZOSOpenTools/gituiport/actions/workflows/bump.yml)

# gitui

zopen port of gitui - a blazing-fast terminal UI for git written in Rust

# Installation and Usage

Use the zopen package manager ([QuickStart Guide](https://zopen.community/#/Guides/QuickStart)) to install:
```bash
zopen install gitui
```

# Building from Source

1. Clone the repository:
```bash
git clone https://github.com/zopencommunity/gituiport.git
cd gituiport
```
2. Build using zopen:
```bash
zopen build -vv
```

See the [zopen porting guide](https://zopen.community/#/Guides/Porting) for more details.

# Documentation


# Troubleshooting

# Contributing
Contributions are welcome! Please follow the [zopen contribution guidelines](https://github.com/zopencommunity/meta/blob/main/CONTRIBUTING.md).


## Environment configuration

All machine-specific configuration comes from environment variables —
nothing is hardcoded. Copy `lop-env.example` to `lop-env.local`
(gitignored) and fill in your site's values, or export them before
running `zopen build`:

| Variable | Purpose | Default |
|---|---|---|
| `LOP_HOST` | `user@host` of the LoP (Linux on Power) build machine | **none — required** |
| `LOP_CARGO` | cargo matching the cross rustc version (not latest) | **none — required** |
| `LOP_CARGO_HOME_BIN` | dir containing that cargo | **none — required** |
| `LOP_PYTHON` | z/OS python3 for binary-safe transfers | `python3` from PATH |
| `LOP_RUSTC` | IBM s390x-ibm-zos cross rustc | shared GSA install |
| `LOP_LLVM_BIN` | rustcross llvm tools (llvm-ar, llc) | shared GSA install |
| `ZOS_CLANG` / `ZOS_CLANGXX` | z/OS clang for the native link | `clang` / `clang++` from PATH¹ |
| `RUST_TARGET` | Rust target triple | `s390x-ibm-zos` |
| `RUST_OVERLAYS` | LoP crate-overlay directory (rewrites the `@RUST_OVERLAYS@` placeholder in `zos.patch`) | `$HOME/rust_overlays` |

¹ zopen-build resets PATH for the build environment, so an absolute path
in `lop-env.local` is usually needed.

deltaport additionally needs `LIBONIG_A` (zopen oniguruma's `libonig.a`).

See `lop-env.example` for a ready-to-copy template.
