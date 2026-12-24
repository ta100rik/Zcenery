# The website with its library. Build from the repository root:
#   docker build -t zcenery-site -f apps/server/Dockerfile .
#   docker run -p 8080:8080 -v zcenery-library:/data/library zcenery-site
FROM node:22-slim
WORKDIR /app/apps/server
COPY apps/server/package.json apps/server/package-lock.json ./
RUN npm ci --omit=dev --no-audit --no-fund
COPY apps/server/src ./src
COPY apps/web/site /app/apps/web/site
COPY data/examples /app/data/examples
# Shared library files (D145) live here: mount a volume to keep them.
ENV HOST=0.0.0.0 PORT=8080 NODE_ENV=production LIBRARY_DIR=/data/library
# Which code this is, for the admin screen: --build-arg VERSION=$(git rev-parse --short HEAD)
ARG VERSION=
ENV VERSION=$VERSION
RUN mkdir -p /data/library && chown node /data/library
VOLUME /data/library
USER node
EXPOSE 8080
CMD ["node", "--experimental-strip-types", "--no-warnings=ExperimentalWarning", "src/main.ts"]
