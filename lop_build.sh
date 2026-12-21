#!/bin/bash
# gituiport LoP build iteration: package local tree, push, build, report
set -e
PORT_DIR="$(cd "$(dirname "$0")" && pwd)"
. "${PORT_DIR}/zopen-lop-lib"

cd "${PORT_DIR}/gitui"
GTAR="/home/haritha/zopen_23may/zopen/usr/local/altbin/tar"
TARBALL="/tmp/gitui_src_$$.tar"
"${GTAR}" cf "${TARBALL}" --exclude=.git --exclude=target .
${LOP_SSH} "${LOP_HOST}" "rm -rf ${LOP_WORK_DIR} && mkdir -p ${LOP_WORK_DIR}"
lop_put_file "${TARBALL}" "${LOP_WORK_DIR}/src.tar"
rm -f "${TARBALL}"

${LOP_SSH} "${LOP_HOST}" \
  WORK_DIR="${LOP_WORK_DIR}" \
  RUSTC_BIN="${LOP_RUSTC}" \
  CARGO_BIN="${LOP_CARGO}" \
  bash <<'EOF'
set -e
cd "$WORK_DIR"
mkdir -p src && tar xf src.tar -C src
cd src
export RUSTC="$RUSTC_BIN"
# use the LoP-native libgit2 1.9.4 for headers/pkg-config; the actual
# libgit2 linked on z/OS is built natively with clang (GOFF)
export LIBGIT2_NO_VENDOR=1
# fresh resolution so the [patch.crates-io] overlays apply from the start
rm -f Cargo.lock
# zeroize 1.9 uses inline asm (unsupported by the z/OS cross rustc)
"$CARGO_BIN" update -p zeroize --precise 1.8.1 2>/dev/null || true
# libgit2-sys 0.18.9 vendors 1.9.8; pin to the one matching our native
# z/OS libgit2 build (1.9.4)
"$CARGO_BIN" update -p libgit2-sys --precise 0.18.5+1.9.4 2>/dev/null || true
export PKG_CONFIG_PATH="$HOME/libgit2-lop/install/lib64/pkgconfig"
export PKG_CONFIG_ALLOW_CROSS=1
# Cargo.lock pins newer crates than rustc 1.86 supports; re-resolve
"$CARGO_BIN" update -p time --precise 0.3.36 2>/dev/null || true
echo "=== cargo build (attempt) ==="
"$CARGO_BIN" build --release --target s390x-ibm-zos --ignore-rust-version > /tmp/skim_cargo.log 2>&1 || true
grep -cE "^error" /tmp/skim_cargo.log || true
grep -E "^error" -A6 /tmp/skim_cargo.log | head -60
python3 - <<'PYE'
import json
seen = 0
for line in open("/tmp/skim_cargo.log", errors="replace"):
    line = line.strip()
    if not line.startswith("{"): continue
    try: d = json.loads(line)
    except: continue
    if d.get("reason") == "compiler-message":
        m = d["message"]
        if m.get("level") == "error":
            sp = m.get("spans") or [{}]
            print("ERR:", m["message"][:110], "|", sp[0].get("file_name","")[:70], sp[0].get("line_start",""))
            seen += 1
            if seen > 25: break
PYE
exit 1
EOF
