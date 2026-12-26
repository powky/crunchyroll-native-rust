# Everything a build for the TV needs, on Linux: tools/docker/run.sh <command> runs in it. The versions are the ones
# the releases are built with.
FROM rust:1.99.1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends python3-pip nodejs npm && rm -rf /var/lib/apt/lists/* \
	&& pip install --break-system-packages --no-cache-dir ziglang==0.17.1 \
	&& rustup target add armv7-unknown-linux-gnueabi \
	&& cargo install --locked cargo-zigbuild --version 0.24.1 \
	&& rm -rf /usr/local/cargo/registry \
	&& chmod -R a+rwX /usr/local/lib/python3*/dist-packages/ziglang/lib/libc
# (cargo-zigbuild adds a header there, and builds run as whoever owns the checkout)
