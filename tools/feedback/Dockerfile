# The feedback service (README.md): Bun, its own SQLite, no packages. Runs as the image's
# unprivileged user `bun`; the database lives on the volume at /data.
FROM oven/bun:1-slim
WORKDIR /app
COPY package.json ./
COPY src ./src
RUN mkdir -p /data && chown bun:bun /data
USER bun
ENV NODE_ENV=production FEEDBACK_DB=/data/feedback.sqlite FEEDBACK_PORT=8787 FEEDBACK_HOST=0.0.0.0
EXPOSE 8787
VOLUME ["/data"]
HEALTHCHECK --interval=60s --timeout=5s --start-period=10s \
  CMD ["bun", "-e", "fetch('http://127.0.0.1:8787/api/feedback/health').then(r => process.exit(r.ok ? 0 : 1), () => process.exit(1))"]
CMD ["bun", "src/server.ts"]
