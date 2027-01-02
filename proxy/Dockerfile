# syntax=docker/dockerfile:1

FROM nginx:1.29-alpine

LABEL org.opencontainers.image.version="0.1.0-development"

ENV MAYOTEE_PROXY_FRONTEND_URI=http://host.docker.internal:12500 \
    MAYOTEE_PROXY_BACKEND_URI=http://host.docker.internal:12501 \
    MAYOTEE_PROXY_GRPC_URI=grpc://host.docker.internal:12502 \
    MAYOTEE_PROXY_STORAGE_URI=http://host.docker.internal:9000

RUN rm -f /etc/nginx/conf.d/default.conf

COPY nginx.conf /etc/nginx/nginx.conf
COPY server.conf.template /etc/nginx/templates/default.conf.template

EXPOSE 80 9090

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1/healthz >/dev/null || exit 1
