# syntax=docker/dockerfile:1

FROM node:24-alpine AS build

RUN corepack enable

WORKDIR /app/proto

COPY proto/package.json proto/pnpm-lock.yaml proto/tsconfig.json ./
COPY proto/gen ./gen

RUN --mount=type=cache,id=pnpm-proto,target=/pnpm/store pnpm install --frozen-lockfile
RUN pnpm run build

WORKDIR /app/frontend

COPY frontend/package.json frontend/pnpm-lock.yaml frontend/pnpm-workspace.yaml ./

RUN --mount=type=cache,id=pnpm-frontend,target=/pnpm/store pnpm install --frozen-lockfile

COPY frontend/ ./

RUN pnpm exec svelte-kit sync && pnpm run build

RUN --mount=type=cache,id=pnpm-frontend,target=/pnpm/store pnpm prune --prod --ignore-scripts

FROM node:24-alpine

WORKDIR /app

RUN addgroup -S app && adduser -S -G app app

COPY --from=build --chown=app:app /app/frontend/build ./build
COPY --from=build --chown=app:app /app/frontend/node_modules ./node_modules
COPY --from=build --chown=app:app /app/frontend/package.json ./package.json

USER app

ENV NODE_ENV=production \
    PORT=3000 \
    HOST=0.0.0.0 \
    BODY_SIZE_LIMIT=6M

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
    CMD node -e "fetch('http://127.0.0.1:'+(process.env.PORT||3000)+'/sign-in').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"

CMD ["node", "build"]
