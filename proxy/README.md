# Mayotee proxy

Nginx gateway for the Mayotee frontend, HTTP API, gRPC API, and object storage.

## Exposed routes

| External route | Upstream | Purpose |
| --- | --- | --- |
| `GET /healthz` | Gateway | Gateway health |
| `/api/...` | `MAYOTEE_PROXY_BACKEND_URI` | Backend HTTP API, `/api` stripped |
| `/storage/<bucket>/<key>` | `MAYOTEE_PROXY_STORAGE_URI` | Presigned object reads, `GET`/`HEAD` only |
| `/` | `MAYOTEE_PROXY_FRONTEND_URI` | SvelteKit frontend |
| `:9090` (host `12504` by default) | `MAYOTEE_PROXY_GRPC_URI` | Backend gRPC over HTTP/2 |

`/api/v1/users` reaches the backend as `/v1/users`. The backend sees the original
path after `/api` is removed. A client HTTP base URL is therefore
`http://<gateway>/api`, and its relative `v1/...` paths pass through unchanged.

The frontend location preserves the incoming host and forwarding headers, and also
supports WebSocket upgrades so a development Vite server can be proxied.

The gRPC route uses a dedicated HTTP/2 listener because gRPC method paths start at
the service root (`/mayotee.v1.VersionService/...`) and cannot carry a path prefix.
Point the SvelteKit frontend at it with:

```dotenv
MAYOTEE_FE_API_TRANSPORT=grpc
MAYOTEE_FE_API_BASE_URL=grpc://<gateway>:12504
```

## Service configuration

Frontend using the HTTP gateway:

```dotenv
MAYOTEE_FE_API_TRANSPORT=http
MAYOTEE_FE_API_BASE_URL=http://<gateway>/api
```

Backend using the gateway publicly:

```dotenv
MAYOTEE_BE_PUBLIC_API_BASE_URL=http://<gateway>/api
MAYOTEE_BE_HTTP_CORS_ORIGINS=http://<gateway>
# Only when avatar object storage is proxied here.
MAYOTEE_BE_S3_BASE_URL_REPLACE=http://<gateway>/storage
```

The frontend container also needs its public `ORIGIN` set for SvelteKit form-origin
checks. The Compose default is `http://localhost:12503`; override
`DOCKER_COMPOSE_ORIGIN` for the deployed hostname.

The gateway performs no authentication or authorization.

## Why `/storage` is not rewritten to anything but the bucket path

A presigned URL is signed over its path and `Host`. The backend signs the path
object storage receives (`/<bucket>/<key>`) and prepends `/storage` for the browser.
This gateway strips exactly `/storage/` and forwards `Host` unchanged. Rewriting to
a different path, adding a segment, or normalising the host makes object storage
reject the signature with `403`.

Writes are denied at the gateway: the backend uploads over its private network with
credentials that never leave it.

## Why upstreams use literal hosts

No `resolver` is configured, and `proxy_pass`/`grpc_pass` take literal hosts rather
than variables. A variable forces request-time resolution through Docker's embedded
DNS, which does not know `host.docker.internal` because that name lives in
`/etc/hosts`; nginx then answers `502` even though the upstream is reachable.

The defaults point at host-published services:

- frontend: `host.docker.internal:12500`
- backend HTTP: `host.docker.internal:12501`
- backend gRPC: `host.docker.internal:12502`
- object storage: `host.docker.internal:9000`

If an upstream is changed to a Compose service name, it is in Docker DNS. Switch
that upstream to `resolver 127.0.0.11` plus a variable at the same time, or the
gateway answers `502`.

## Run

```sh
cp .env.example .env
docker compose up -d --build
```

The gateway listens on `12503` for HTTP and `12504` for gRPC by default.

## Verification

```sh
docker compose config
docker compose build
docker compose exec app nginx -t
```

Then confirm:

- `GET /healthz` returns `200 ok`
- `GET /api/v1/version` reaches the backend as `/v1/version`
- `GET /sign-in` returns the frontend page
- a gRPC `VersionService/GetVersion` call to port `12504` succeeds
- a presigned `/storage/...` GET succeeds and PUT is denied
