# syntax=docker/dockerfile:1

FROM node:24-slim AS base
ENV PNPM_HOME=/pnpm PATH=/pnpm:$PATH CI=true npm_config_store_dir=/pnpm/store
RUN npm install -g pnpm@12.14.0
WORKDIR /app

# Download packages keyed on the lockfile alone, so package.json edits (version, scripts) do not refetch.
FROM base AS fetch
COPY pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm fetch

# Production dependencies only (the server's runtime needs: steam-user, steam-session, globaloffensive, qrcode).
FROM fetch AS prod-deps
COPY package.json ./
RUN pnpm install --offline --frozen-lockfile --prod --ignore-scripts

# Build the web app.
FROM fetch AS build
COPY package.json ./
RUN pnpm install --offline --frozen-lockfile --ignore-scripts
# Config first, then assets, then source: src edits are the most frequent.
COPY index.html tsconfig*.json vite.config.ts ./
COPY public ./public
COPY src ./src
# The app imports the community data files (patterns, attachments) at build time.
COPY data ./data
RUN pnpm exec vp build

FROM node:24-slim AS runtime
ENV NODE_ENV=production \
    OPENINVENTORY_HOST=0.0.0.0 \
    OPENINVENTORY_PORT=3000 \
    OPENINVENTORY_DATA_DIR=/data \
    OPENINVENTORY_WEB_DIR=/app/dist
WORKDIR /app
# Ordered least to most volatile. dist changes on every web edit, so it goes last.
RUN mkdir -p /data && chown node:node /data
COPY --from=prod-deps /app/node_modules ./node_modules
COPY package.json ./
# The server shares config and type constants with the web app.
COPY src/lib ./src/lib
# ...and the server reads the same pattern and attachment data.
COPY data ./data
COPY server ./server
COPY --from=build /app/dist ./dist
USER node
VOLUME /data
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=30s CMD node -e "fetch('http://127.0.0.1:3000/healthz').then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))"
CMD ["node", "server/index.ts"]
