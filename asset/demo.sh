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

if [ -f ./target/release/gh-spinner ]; then
  CMD="./target/release/gh-spinner"
else
  CMD="gh spinner"
fi

printf '%s\n' "$JUSTFILE" | "$CMD" run --action install --message curl -- just --justfile /dev/stdin --working-directory . install-curl
printf '%s\n' "$JUSTFILE" | "$CMD" run --action install --message strace -- just --justfile /dev/stdin --working-directory . install-strace
