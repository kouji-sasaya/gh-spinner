#!/bin/sh
set -e

JUSTFILE=$(cat << EOS
install-curl:
  #!/usr/bin/env bash
  sudo apt-get -y install curl

install-strace:
  #!/usr/bin/env bash
  sudo apt-get -y install strace

EOS
)

echo "${JUSTFILE}" | cargo run run | just --justfile /dev/stdin --working-directory . install-curl
echo "${JUSTFILE}" | cargo run run | just --justfile /dev/stdin --working-directory . install-strace
