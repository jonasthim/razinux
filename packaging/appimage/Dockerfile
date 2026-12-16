ARG BASE_IMAGE
FROM ${BASE_IMAGE}
ENV DEBIAN_FRONTEND=noninteractive
RUN set -eu; \
    for attempt in 1 2 3; do \
        rm -rf /var/lib/apt/lists/*; \
        if apt-get -o Acquire::http::No-Cache=true update --error-on=any \
            && apt-get -o Acquire::http::No-Cache=true install -y --no-install-recommends \
                build-essential clang libclang-rt-dev binutils make python3 meson \
                ninja-build autoconf automake libtool pkg-config linux-libc-dev patch \
                xz-utils file ca-certificates; then \
            apt-get clean; \
            rm -rf /var/lib/apt/lists/*; \
            exit 0; \
        fi; \
        if [ "$attempt" -eq 3 ]; then exit 1; fi; \
        sleep "$((attempt * 5))"; \
    done
