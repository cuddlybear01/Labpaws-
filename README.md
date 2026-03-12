# LabPaws

This repo contains:
- An Anchor (Solana) program under `programs/labpaws/`
- A static demo website under `site/` (deployed via GitHub Pages)

## GitHub Pages deployment (automatic)

This repo includes a GitHub Actions workflow that deploys `site/` to GitHub Pages on every push to `main`.

### One-time GitHub settings

In your GitHub repo:
- Go to **Settings → Pages**
- Under **Build and deployment**, set:
  - **Source**: `GitHub Actions`

Then push to `main`. The deployed URL will appear in the workflow run output.

## Run the site locally

From the repo root:

```bash
python3 serve_site.py
```

Open `http://127.0.0.1:5173`.

