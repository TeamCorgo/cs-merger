FROM rust:1.97-alpine AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo test --locked && cargo build --release --locked

FROM scratch
COPY --from=build /src/target/release/cstorm-patcher /cstorm-patcher
ENTRYPOINT ["/cstorm-patcher"]
