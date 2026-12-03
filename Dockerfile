ARG RUST_VERSION="1.99"

FROM rust:$RUST_VERSION AS builder
WORKDIR "/app/"
COPY "." "."
RUN cargo build --release

FROM gcr.io/distroless/cc
WORKDIR "/app/"
COPY --from=builder "/app/target/release/REPO NAME" "."

ENTRYPOINT ["./REPO NAME"]


# MANUAL BUILD:

# build docker image, save in tar, remove image so only tar remains
# docker build -t "9-fs/REPO NAME:latest" --no-cache . && docker save "9-fs/REPO NAME:latest" > "docker-image.tar" && docker rmi "9-fs/REPO NAME:latest"

# on deployment environment load docker image from tar file
# docker load < "/mnt/user/appdata/docker-image.tar"