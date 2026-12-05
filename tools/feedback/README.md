# The feedback service

The game's "Feedback" form (`executor-wasm/feedback.js`, on the title screen, the pause menu and
the "cannot run" page) posts here. It is a small Bun + TypeScript HTTP service with its own SQLite
file, in a Docker container on the VPS, behind the site's nginx at `https://choreagry.com/api/feedback`.

- `POST /api/feedback` keeps one entry: `text` (required, 4000 characters at most), `rating`
  (1–5, optional), `name` and `email` (optional), `details` (the game's: build, scene and stage,
  position, district, street, time of day, day, browser, user agent, GPU, backend, quality,
  screen; only these keys, each 400 characters at most) and `log` (the page's last 200 lines,
  cut to its newest 64 KB). Anything else is dropped. 201 `{ ok: true }`, or 400 / 413 / 415 /
  429 with `{ ok: false, error }`.
- `GET /api/feedback/health` answers `{ ok: true }`. The page asks it before it shows the form.
- No other route, and no way to read the entries over the web (`bun run list` on the server).
- Five posts an address in ten minutes (in memory; `FEEDBACK_RATE`), then 429.
- A hidden field (`website`) that only a form-filling bot fills in: such a post is thanked and
  dropped.
- The player's address is never stored or logged. It is hashed with a secret salt
  (`FEEDBACK_SALT`, sha256), and only the hash is kept: it is the rate limit's key, and it tells
  repeat senders apart. The service logs its start and its errors, never a message.
- Entries are kept until you delete them, unless `FEEDBACK_RETENTION_DAYS` is set (checked
  hourly).

Files: `src/server.ts` (start-up and settings), `src/app.ts` (the requests), `src/validate.ts`
(what is accepted), `src/limit.ts` (the rate limit), `src/db.ts` (the table), `src/cli.ts`
(list, show, export), `test/` (`bun test`), `Dockerfile`, `docker-compose.yml`, `.env.example`,
`nginx-feedback.conf`.

## Tests

    cd tools/feedback && bun test

There are no packages to install. On the Studio:
`CAG_SLOT=feedback harness/remote.sh sh 'export PATH=$HOME/.bun/bin:$PATH; cd tools/feedback && bun test'`.
The page side is `harness/scenarios/feedback.hw` (the form from the pause menu, the game held, the
keys kept from it, a stand-in service) and `node harness/browsers.mjs pages` (no service: "isn't
available").

## Trying it locally

    cd tools/feedback && FEEDBACK_SALT=local-test-salt-123 FEEDBACK_DB=/tmp/feedback.sqlite FEEDBACK_HOST=127.0.0.1 bun run start
    node tools/serve/serve.mjs --feedback http://127.0.0.1:8787     # the page at http://127.0.0.1:4173
    cd tools/feedback && FEEDBACK_DB=/tmp/feedback.sqlite bun run list

Without `--feedback`, `serve.mjs` answers `/api/feedback` with a 404, and the form says
"Feedback isn't available right now".

## Deploying it on the VPS (once, with sudo)

The VPS is Debian 13 with nginx, shared with other sites. Nothing here touches them: one
container listening on `127.0.0.1:8787`, one snippet file, and one `include` line in
`/etc/nginx/conf.d/choreagry.com.conf`.

**1. Copy the files up** (from the laptop, through the Studio, which holds the SSH key; this
sends this checkout's `tools/feedback`, without the tests):

    CAG_SLOT=play harness/remote.sh sh 'rsync -a --delete --exclude test --exclude .env --exclude "*.sqlite*" tools/feedback/ choreagry.com:chore-a-gry-feedback/'

Then on the VPS (`ssh ws@choreagry.com`):

**2. Docker, if it is missing** (Docker's own packages for Debian, with the compose plugin):

    if ! command -v docker >/dev/null; then
      sudo apt-get update
      sudo apt-get install -y ca-certificates curl
      sudo install -m 0755 -d /etc/apt/keyrings
      sudo curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc
      sudo chmod a+r /etc/apt/keyrings/docker.asc
      echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian $(. /etc/os-release && echo "$VERSION_CODENAME") stable" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null
      sudo apt-get update
      sudo apt-get install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
    fi
    sudo docker compose version

**3. The files in place, and the secret** (`.env` is made here and never leaves the server):

    sudo mkdir -p /opt/chore-a-gry-feedback
    sudo rsync -a --delete --exclude .env ~/chore-a-gry-feedback/ /opt/chore-a-gry-feedback/
    cd /opt/chore-a-gry-feedback
    [ -f .env ] || { sudo cp .env.example .env && sudo sed -i "s/^FEEDBACK_SALT=.*/FEEDBACK_SALT=$(openssl rand -hex 32)/" .env; }
    sudo chmod 600 .env

**4. Start it**, and check it answers on the server itself (and only there):

    sudo docker compose up -d --build
    sudo docker compose ps
    curl -s http://127.0.0.1:8787/api/feedback/health          # {"ok":true}
    sudo ss -ltnp | grep 8787                                   # 127.0.0.1:8787 only

`restart: unless-stopped` brings it back after a reboot (Docker's service is enabled by its
package).

**5. nginx: the snippet, and the line that includes it.** The snippet goes in `snippets/`; the
`include` goes in the **https** server block of the site (the one with `listen 443 ssl`, which
certbot made of the original block: it holds `root /var/www/choreagry`), before
`location / {`:

    sudo cp /opt/chore-a-gry-feedback/nginx-feedback.conf /etc/nginx/snippets/choreagry-feedback.conf
    sudo cp /etc/nginx/conf.d/choreagry.com.conf ~/choreagry.com.conf.bak
    sudo grep -q choreagry-feedback /etc/nginx/conf.d/choreagry.com.conf || \
      sudo sed -i 's|^\(\s*\)location / { try_files|\1include /etc/nginx/snippets/choreagry-feedback*.conf;\n&|' /etc/nginx/conf.d/choreagry.com.conf
    sudo grep -n -B3 -A1 choreagry-feedback /etc/nginx/conf.d/choreagry.com.conf

Check the `include` landed once, in the block with `listen 443 ssl` (if the file has a second
block with `root` and `location / { try_files`, take the line out of the port-80 one, which only
redirects). By hand instead: `sudo nano /etc/nginx/conf.d/choreagry.com.conf` and add
`include /etc/nginx/snippets/choreagry-feedback*.conf;` above `location / { try_files $uri $uri/ =404; }`
in the 443 block. (The `*` makes nginx accept the line even with no snippet there.)

**6. Test the config, and reload:**

    sudo nginx -t
    sudo systemctl reload nginx

**7. From outside:**

    curl -s https://choreagry.com/api/feedback/health                       # {"ok":true}
    curl -s -o /dev/null -w '%{http_code}\n' https://choreagry.com/api/feedback   # 403 (GET is refused)
    curl -s -X POST -H 'content-type: application/json' -d '{"text":"test from the deploy"}' https://choreagry.com/api/feedback   # {"ok":true}

**8. The page.** The form ships with the page (`feedback.js`, `beta.js`, `main.js`,
`gamepad.js`, `beta.css`, `config.js`, `index.html`): the next release through
`tools/deploy/deploy.sh` (CLAUDE.md, "Deploying the beta") puts it up. Until the service is up,
the button says "Feedback isn't available right now".

## Reading the entries (on the VPS)

    cd /opt/chore-a-gry-feedback
    sudo docker compose exec feedback bun run list            # the newest 50; --all, --limit N
    sudo docker compose exec feedback bun run show 12         # one in full, with its details and log
    sudo docker compose exec -T feedback bun run export > ~/feedback.csv            # all, as CSV
    sudo docker compose exec -T feedback bun run export --no-log > ~/feedback.csv   # without the logs

The database is opened read-only for these. To delete one: `sudo docker compose exec feedback bun -e
"new (require('bun:sqlite').Database)('/data/feedback.sqlite').run('DELETE FROM feedback WHERE id = 12')"`.

## Updating it

Step 1 again from the laptop, then on the VPS:

    sudo rsync -a --delete --exclude .env ~/chore-a-gry-feedback/ /opt/chore-a-gry-feedback/
    cd /opt/chore-a-gry-feedback && sudo docker compose up -d --build

The entries stay on the volume (`chore-a-gry-feedback_feedback-data`). A backup (a consistent
copy made beside the database, then copied out):

    sudo docker compose exec feedback bun -e "new (require('bun:sqlite').Database)('/data/feedback.sqlite').run(\"VACUUM INTO '/data/backup.sqlite'\")"
    sudo docker compose cp feedback:/data/backup.sqlite ~/feedback-backup.sqlite
    sudo docker compose exec feedback rm /data/backup.sqlite

## Settings (`.env`)

| | |
|---|---|
| `FEEDBACK_SALT` | required: the secret the addresses are hashed with (`openssl rand -hex 32`). Changing it makes old hashes unmatched, nothing else |
| `FEEDBACK_RATE` | posts an address in ten minutes (5) |
| `FEEDBACK_RETENTION_DAYS` | delete entries older than this (0: keep them) |

The container runs as the image's user `bun` (not root), with a read-only root file system, no
capabilities and 256 MB at most; only the volume at `/data` is written.
