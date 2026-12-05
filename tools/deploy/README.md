# Deploying the beta (B13)

The game is static files behind Nginx on the VPS at https://choreagry.com/ (Debian 13, shared
with other sites, each in its own `/etc/nginx/conf.d/*.conf`). The build machine (the Mac Studio)
holds the SSH key; the laptop does not deploy directly.

**Once, by hand (needs sudo):** `server-setup.sh`, copied to the server and run as
`sudo sh ~/choreagry-setup.sh`. It makes `/var/www/choreagry` (owned by `ws`, read by
`www-data`), the site file `/etc/nginx/conf.d/choreagry.com.conf` (static files only, gzip_static,
`application/wasm`, the cache rules of `tools/serve/serve.mjs`, **no access logs** as the author
chose on 2026-11-30, nothing hidden served) and the Let's Encrypt certificate with an
http-to-https redirect (certbot renews it with the server's other certificates). The site is
public.

**Each release (no sudo):** build a commit in a work folder on the Studio, then deploy from it:

    CAG_SLOT=play harness/remote.sh build --client webgpu --no-test
    CAG_SLOT=play harness/remote.sh sh 'sh tools/deploy/deploy.sh'

`deploy.sh` stages exactly what `serve.mjs` serves (never `voice/raw`, the scripts or `.git`),
writes `music/index.json`, gzips what should go compressed, and uploads everything but the page
first and the page last. Only deploy a commit of `main` that has passed the full tests.

**The feedback form's service** (`/api/feedback`) is not static: a container of its own on the
same server, behind an nginx snippet included in this site. It is set up once by hand, with
sudo; `tools/feedback/README.md` has the steps. Until it is, the page's form says feedback isn't
available.
