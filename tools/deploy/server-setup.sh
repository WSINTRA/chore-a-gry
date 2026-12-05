#!/bin/sh
# One-off setup for choreagry.com on this server (run once: sudo sh ~/choreagry-setup.sh).
# Adds a site of its own beside the others (kenorryu.com, newglobalware.com) and touches nothing of
# theirs: a folder for the game's static files, one nginx file in conf.d, and a certificate.
set -eu

# 1. Where the game's files go: owned by ws (who deploys) and readable by nginx (www-data).
mkdir -p /var/www/choreagry
chown ws:www-data /var/www/choreagry
chmod 2755 /var/www/choreagry
[ -f /var/www/choreagry/index.html ] || echo '<!doctype html><title>Chore-A-Gry</title><p>Coming shortly.' > /var/www/choreagry/index.html

# 2. The site. Static files only; the precompressed .gz copies beside each file are sent to
#    browsers that take gzip (the wasm goes from 32 MB to about 9). No access logs (beta B14).
cat > /etc/nginx/conf.d/choreagry.com.conf <<'EOF'
server {
    listen 80;
    listen [::]:80;
    server_name choreagry.com;

    root /var/www/choreagry;
    index index.html;

    access_log off;
    error_log /var/log/nginx/choreagry.com-error.log warn;

    gzip_static on;
    gzip_vary on;
    charset utf-8;
    charset_types text/css application/javascript application/json text/plain;
    # (the usual types, and the three of the game's that nginx does not know)
    include /etc/nginx/mime.types;
    types { image/ktx2 ktx2; audio/ogg opus; text/javascript mjs; }

    # the page, its scripts and the build: always asked whether they changed
    add_header Cache-Control "no-cache" always;
    add_header X-Content-Type-Options "nosniff" always;

    # models, textures, music and voice takes: kept five minutes without asking
    location ~ ^/(assets|assets-webgpu|voice/takes)/ {
        add_header Cache-Control "public, max-age=300" always;
        add_header X-Content-Type-Options "nosniff" always;
        try_files $uri =404;
    }
    location ~ ^/music/(?!index\.json$) {
        add_header Cache-Control "public, max-age=300" always;
        add_header X-Content-Type-Options "nosniff" always;
        try_files $uri =404;
    }

    # nothing hidden (dotfiles), and nothing but files
    location ~ /\. { return 404; }
    # the feedback form's service, once it is set up (tools/feedback/README.md; no file, no line)
    include /etc/nginx/snippets/choreagry-feedback*.conf;
    location / { try_files $uri $uri/ =404; }
}
EOF

nginx -t
systemctl reload nginx

# 3. https (WebGPU is only offered to secure pages). certbot adds the 443 server and the redirect
#    to this file, as it did for the other sites here.
certbot --nginx -d choreagry.com --redirect --non-interactive --agree-tos --keep-until-expiring
nginx -t
systemctl reload nginx
echo "choreagry.com is set up: https://choreagry.com/"
