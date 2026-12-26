#!/bin/sh
# Runs a command in the build image (made the first time), with the crates and the build kept between runs:
#   tools/docker/run.sh cargo test --workspace
#   tools/docker/run.sh ./tools/build.sh
set -e
cd "$(dirname "$0")/../.."
docker build -q -t crunchy-build tools/docker >/dev/null
CACHE=${CRUNCHY_CACHE:-$HOME/.cache/crunchy-build}
mkdir -p "$CACHE/registry" "$CACHE/target"
exec docker run --rm --init -u "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_TERM_COLOR=never \
	-v "$PWD:/src" -w /src -v "$CACHE/registry:/usr/local/cargo/registry" -v "$CACHE/target:/src/target" \
	crunchy-build "$@"
