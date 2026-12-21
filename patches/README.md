# gituiport patches

## zos.patch
Applied to the gitui v0.28.1 source for z/OS cross-compilation:

1. **Root Cargo.toml**:
   - default features drop `ghemoji` (network fetch at build time) and
     `vendor-openssl`; `notify`/`notify-debouncer-mini` removed (no
     inotify on z/OS)
   - `[profile.release] lto = false` (final link is the z/OS binder)
   - `[patch.crates-io]` overlay section for the z/OS crate overlays
2. **asyncgit/Cargo.toml**:
   - `git2` without default features (no https/ssh -> no OpenSSL/libssh2
     C builds); `gix` without `max-performance` (no zlib-ng C)
   - `openssl-sys` optional dep removed
3. **src/watcher.rs**: inotify-based notify watcher replaced with a
   recursive mtime-polling watcher (2s interval, matching the upstream
   debouncer timeout)
4. **git2-hooks/Cargo.toml**: git2 without default features (no
   https/ssh -> no OpenSSL/libssh2 C dependencies at link time)
5. **src/main.rs**: backtrace crate removed (references _Unwind_*
   which z/OS does not provide) - panics report location only;
   rustc 1.86-nightly feature gates (const_vec_string_slice,
   const_cell, let_chains, if_let_guard)
6. **filetreelist/src/lib.rs**: const_vec_string_slice feature gate

## Native C dependency
libgit2 1.9.4 is built natively on z/OS with clang (see `libgit2/` and
the build recipe below) and linked at the final z/OS link:

```
cmake .. -DCMAKE_C_COMPILER=clang \
  -DCMAKE_C_FLAGS="-fzos-le-char-mode=ascii -D_UNIX03_SOURCE -D_ALL_SOURCE \
    -D_OPEN_THREADS=3 -D_POSIX_THREADS -D_LARGE_TIME_API -D__XPLAT__ \
    -isystem $ZOSLIB/include -include .../zos-v2r5-symbolfixes.h" \
  -DCMAKE_C_STANDARD=11 -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTS=OFF -DBUILD_CLI=OFF \
  -DUSE_SSH=OFF -DUSE_HTTPS=OFF -DUSE_HTTP_PARSER=builtin -DUSE_BUNDLED_ZLIB=ON \
  -DREGEX_BACKEND=builtin -DUSE_ICONV=OFF -DUSE_NSEC=OFF -DUSE_SHA256=ON \
  -DUSE_NTLMCLIENT=OFF -DUSE_GSSAPI=OFF
```
z/OS source fixes: stdbool include, off64_t guard, z/OS
pthread_getspecific two-arg form, sigwait one-arg form, MAP_FAILED
definition.

On LoP, libgit2 1.9.4 is also built natively (ppc64le) purely to provide
headers + pkg-config for `libgit2-sys` with `LIBGIT2_NO_VENDOR=1` and
`PKG_CONFIG_ALLOW_CROSS=1`.

## smoke_test.sh (not a patch)
Runs `gitui --version` and validates the output prefix.

## Overlay dependencies (on LoP, ~/rust_overlays/)
- libc-zos, crossterm-0.28-zos (poll-based event source, libc feature),
  ratatui-0.29-zos, tui-textarea-zos, tempfile-zos (fuller stub with
  Builder/TempPath/PersistError), rustix-zos (minimal fs::Stat/lstat/
  fstat stub), filetime-zos (no lutimes), time-zos, time-macros-zos,
  encoding-rs-zos (0.8.35 - 0.8.44 hits an LLVM z/OS backend bug),
  frizbee-zos, plist-zos, git2-zos, gimli-zos, easy-cast-zos (std::ops
  range impls only), getrandom-zos
