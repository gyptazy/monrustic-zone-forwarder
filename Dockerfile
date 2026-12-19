# Container image of the Monrustic zone forwarder.
#
#   docker build -t monrustic-zone-forwarder .
#
# The forwarder transparently relays agent connections to the Monrustic server
# across microsegmented network zones. The Noise protocol handshake is
# end-to-end between each agent and the server; the forwarder cannot decrypt
# agent traffic.
#
# Configure the upstream server address in /etc/monrustic/forwarder.yaml
# (mount a custom config or override with a volume):
#
#   docker run -v ./forwarder.yaml:/etc/monrustic/forwarder.yaml \
#              -p 7071:7071 monrustic-zone-forwarder

FROM rust:1-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 999 monrustic-zone-forwarder \
    && useradd --system --uid 999 --gid monrustic-zone-forwarder \
       --home-dir /nonexistent --no-create-home \
       --shell /usr/sbin/nologin monrustic-zone-forwarder \
    && install -d -m 0750 -g monrustic-zone-forwarder /etc/monrustic
COPY --from=build /src/target/release/monrustic-zone-forwarder /usr/bin/monrustic-zone-forwarder
COPY config/forwarder.yaml /etc/monrustic/forwarder.yaml
RUN chgrp monrustic-zone-forwarder /etc/monrustic/forwarder.yaml \
    && chmod 0640 /etc/monrustic/forwarder.yaml

EXPOSE 7071

USER monrustic-zone-forwarder
ENTRYPOINT ["/usr/bin/monrustic-zone-forwarder"]
CMD ["--config", "/etc/monrustic/forwarder.yaml"]
