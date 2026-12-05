#!/bin/sh
# The container and the nginx snippet, checked on a machine with Docker (the Studio):
#
#   CAG_SLOT=feedback harness/remote.sh sh 'sh tools/feedback/test/docker-check.sh'
#
# Builds the image, starts it with docker-compose.yml under a throwaway project (a test salt, its
# own volume), and checks: it runs as a non-root user, the port is published on 127.0.0.1 only,
# health and a post answer, list and export read the post back, the address is not stored, and
# nginx-feedback.conf passes `nginx -t` and carries a post through (nginx in the container's
# network, so that its 127.0.0.1:8787 is the service). Everything is removed at the end.
set -eu
export PATH="/usr/local/bin:/opt/homebrew/bin:$PATH"
HERE=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d)
P=cagfbcheck
NGX=cagfbcheck-nginx
fail() { echo "FAIL: $*" >&2; exit 1; }
cleanup() {
  docker rm -f "$NGX" >/dev/null 2>&1 || true
  (cd "$WORK/svc" 2>/dev/null && docker compose -p "$P" down -v --rmi all >/dev/null 2>&1) || true
  rm -rf "$WORK"
}
trap cleanup EXIT

cp -R "$HERE" "$WORK/svc"
rm -rf "$WORK/svc/test" "$WORK/svc/.env"
echo "FEEDBACK_SALT=docker-check-salt-0123456789" > "$WORK/svc/.env"
cd "$WORK/svc"
# (another name for the container: the real one's is fixed in the compose file)
sed -i.bak "s/container_name: chore-a-gry-feedback/container_name: $P-feedback/" docker-compose.yml

docker compose -p "$P" build
docker compose -p "$P" up -d
C=$P-feedback
for i in $(seq 1 50); do curl -fs http://127.0.0.1:8787/api/feedback/health >/dev/null 2>&1 && break; sleep 0.2; done
[ "$(curl -fs http://127.0.0.1:8787/api/feedback/health)" = '{"ok":true}' ] || fail "health"
echo "ok health on 127.0.0.1:8787"

user=$(docker exec "$C" id -u)
[ "$user" != 0 ] || fail "runs as root"
echo "ok runs as uid $user ($(docker exec "$C" id -un))"
binds=$(docker port "$C" 8787)
echo "$binds" | grep -qv '^127\.0\.0\.1:' && fail "published beyond 127.0.0.1: $binds"
echo "ok published on $binds only"
docker exec "$C" sh -c 'touch "$HOME/x"' 2>/dev/null && fail "the root file system is writable"
echo "ok read-only root file system"

code=$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'content-type: application/json' -H 'x-real-ip: 192.0.2.99' \
  -d '{"text":"docker check: the cob is in the hedge","rating":2,"details":{"scene":"03-the-yard","build":"Beta 1 · abcdef0 · 2026-12-05"}}' \
  http://127.0.0.1:8787/api/feedback)
[ "$code" = 201 ] || fail "post answered $code"
docker compose -p "$P" exec -T feedback bun run list | grep -q 'the cob is in the hedge' || fail "list"
docker compose -p "$P" exec -T feedback bun run export | grep -q '03-the-yard' || fail "export"
docker compose -p "$P" exec -T feedback bun run export | grep -q '192.0.2.99' && fail "the address was stored"
docker compose -p "$P" logs feedback | grep -q 'cob' && fail "the message was logged"
echo "ok post, list, export; no address stored, nothing of it logged"

# nginx with the snippet, in the service's network namespace
mkdir -p "$WORK/nginx/conf.d" "$WORK/nginx/snippets"
cp nginx-feedback.conf "$WORK/nginx/snippets/choreagry-feedback.conf"
cat > "$WORK/nginx/conf.d/default.conf" <<'EOF'
server {
    listen 8080;
    root /usr/share/nginx/html;
    add_header Cache-Control "no-cache" always;
    location ~ /\. { return 404; }
    include /etc/nginx/snippets/choreagry-feedback*.conf;
    location / { try_files $uri $uri/ =404; }
}
EOF
docker run --rm --network "container:$C" -v "$WORK/nginx/conf.d:/etc/nginx/conf.d:ro" -v "$WORK/nginx/snippets:/etc/nginx/snippets:ro" nginx:alpine nginx -t
docker run -d --name "$NGX" --network "container:$C" -v "$WORK/nginx/conf.d:/etc/nginx/conf.d:ro" -v "$WORK/nginx/snippets:/etc/nginx/snippets:ro" nginx:alpine >/dev/null
sleep 1
ngx() { docker exec "$NGX" sh -c "$1"; }
[ "$(ngx 'wget -qO- http://127.0.0.1:8080/api/feedback/health')" = '{"ok":true}' ] || fail "health through nginx"
ngx "wget -qO- --header 'content-type: application/json' --post-data '{\"text\":\"through nginx\"}' http://127.0.0.1:8080/api/feedback" | grep -q '"ok":true' || fail "post through nginx"
ngx 'wget -qO- http://127.0.0.1:8080/api/feedback' >/dev/null 2>&1 && fail "GET /api/feedback was let through"
ngx 'wget -qO- http://127.0.0.1:8080/api/feedback/list' >/dev/null 2>&1 && fail "/api/feedback/list was let through"
ngx "head -c 150000 /dev/zero | tr '\\0' x > /tmp/big && wget -qO- --header 'content-type: application/json' --post-file /tmp/big http://127.0.0.1:8080/api/feedback" >/dev/null 2>&1 && fail "a 150 KB body was let through"
docker compose -p "$P" exec -T feedback bun run list | grep -q 'through nginx' || fail "the post through nginx was not kept"
echo "ok nginx -t, health and a post through nginx; GET, other paths and a 150 KB body refused"
echo "docker check: all ok"
