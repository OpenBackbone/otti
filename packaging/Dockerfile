# syntax=docker/dockerfile:1
FROM gcr.io/distroless/static-debian12:nonroot@sha256:afa5c872c891853ca7fcf1f12c3edb23f7eeef36189728842dd51042ff57f7ab

ARG TARGETARCH

COPY packaging/server.container.yaml /etc/otti/server.yaml
COPY --chown=65532:65532 packaging/state/ /var/lib/otti/
COPY dist/linux/${TARGETARCH}/otti-server /usr/local/bin/otti-server

USER 65532:65532
VOLUME ["/var/lib/otti"]
EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/otti-server", "serve", "--config", "/etc/otti/server.yaml"]
