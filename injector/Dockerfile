# Build this from the folder above, which holds both injector/ and mods/.
FROM rust:1.97-slim AS build
RUN apt-get update \
    && apt-get install -y --no-install-recommends gcc-mingw-w64-i686 \
    && rustup target add i686-pc-windows-gnu

# The game is a 32-bit Windows program, so the DLLs must be too.
ENV CARGO_BUILD_TARGET=i686-pc-windows-gnu
# Put the compiler's runtime inside the DLLs instead of needing extra files.
ENV RUSTFLAGS="-C target-feature=+crt-static"

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY injector injector
COPY mods mods
RUN cargo build --release --locked --workspace --exclude default-settings

# injector.dll goes next to the game, every other DLL is a mod.
RUN mkdir -p /out/mods \
    && cp target/$CARGO_BUILD_TARGET/release/*.dll /out/mods/ \
    && mv /out/mods/injector.dll /out/

# This tool runs here and not in the game, so build it for Linux.
RUN env -u CARGO_BUILD_TARGET -u RUSTFLAGS \
    cargo run --locked --package default-settings /out/settings.toml

# Only the finished files. `docker build --output <folder>` copies them out.
FROM scratch
COPY --from=build /out /
