build:
    #!/usr/bin/env bash
    set -euo pipefail

    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        PLATFORM="linux"
        EXE_EXT=""
    elif [[ "$OSTYPE" == "darwin"* ]]; then
        PLATFORM="macos"
        EXE_EXT=""
    elif [[ "$OSTYPE" == "msys" || "$OSTYPE" == "win32" ]]; then
        PLATFORM="windows"
        EXE_EXT=".exe"
    else
        PLATFORM="unknown"
        EXE_EXT=""
    fi

    ARCH="$(uname -m)"
    if [[ "$ARCH" == "x86_64" ]]; then
        ARCH="x64"
    elif [[ "$ARCH" == "aarch64" || "$ARCH" == "arm64" ]]; then
        ARCH="arm64"
    fi

    TARGET="${PLATFORM}-${ARCH}"
    echo "Building for: $TARGET"


    echo "Building release binary..."
    cargo build --release

    DIST_DIR="dist/${TARGET}"
    echo "Creating distribution directory: ${DIST_DIR}"
    mkdir -p "${DIST_DIR}/data"

    echo "Copying binary..."
    cp "target/release/gh-spinner${EXE_EXT}" "${DIST_DIR}/"

    echo "Copying data files..."
    cp data/fox.yml data/rat.json "${DIST_DIR}/data/"

    echo "Build complete! Output: ${DIST_DIR}"
    echo "Binary: ${DIST_DIR}/gh-spinner${EXE_EXT}"
    echo "Data files:"
    echo "  - ${DIST_DIR}/data/fox.yml"
    echo "  - ${DIST_DIR}/data/rat.json"


fmt:
    cargo fmt -- --check

clippy:
    echo "Running formatter and linter..."
    cargo clippy -- -D warnings
