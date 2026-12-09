ARG BASE_IMAGE
FROM ${BASE_IMAGE}
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential clang libclang-rt-dev binutils make python3 meson \
    ninja-build autoconf automake libtool pkg-config linux-libc-dev patch \
    xz-utils file ca-certificates && apt-get clean
