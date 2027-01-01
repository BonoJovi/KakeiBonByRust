# Scripts

This directory contains utility scripts for development, release, and statistics.

## Release Scripts

### `check-release.sh`
- **Purpose**: Verifies release build integrity before creating a release tag
- **Usage**: `./scripts/check-release.sh`
- **Checks**:
  1. Release build (`cargo build --release`)
  2. Release tests (`cargo test --release`)
- **When to use**: Run before creating a new version tag to catch build issues early

### `check-release-docs.sh`
- **Purpose**: Verifies that the version and release date agree across version files and docs
- **Usage**: `./scripts/check-release-docs.sh [vX.Y.Z]` (pass the tag to also check the tag name and its commit date)
- **Checks**:
  1. `Cargo.toml`, `tauri.conf.json`, `package.json` have the same version
  2. Newest entry of `CHANGELOG_en.md` / `CHANGELOG_ja.md` is that version, with the same date, not in the future (JST)
  3. Version badge, release link and `Ver.X.Y.Z` announcement in `README.md`, `README_en.md`, `README_ja.md`
  4. Version and `Last Updated` date (not older than the release) in `.ai-context/core/QUICK_REFERENCE.md`
  5. With a tag: tag is `v<version>` and the tagged commit date is within 7 days of the changelog date
- **CI**: Runs in `.github/workflows/release-docs-check.yml` on version tags and on PRs to `main`/`dev` that touch these files

## Development Scripts

### `dev-fcitx.sh`
- **Purpose**: Runs `cargo tauri dev` with `GTK_IM_MODULE=fcitx`
- **Usage**: `./scripts/dev-fcitx.sh` (extra arguments go to `cargo tauri dev`)
- **When to use**: On COSMIC + Fcitx5. Without it, holding Shift and pressing Tab again after leaving a text field reaches the app as a plain Tab (Wayland input-method path). Remove once COSMIC fixes this.

## Test Scripts

### `run-all-tests.sh`
- **Purpose**: Runs the same tests as CI on your machine
- **Usage**: `./scripts/run-all-tests.sh`
- **Runs**:
  1. Rust tests (`cargo test`)
  2. Frontend tests (`npm test` in `tests/frontend`)
- **Note**: Install the frontend test dependencies first with `cd tests/frontend && npm install`. Both suites run even when the first one fails; the script exits with an error when either fails.

## Statistics Scripts

### `fetch_stats.py`
- Fetches traffic statistics from GitHub API (views and clones)
- Accumulates historical data in a Gist
- Stores data locally for graph generation

### `generate_stats_graph.py`
- Generates traffic statistics graph from accumulated data
- Creates a time-series visualization of views and clones
- Saves graph to `docs/stats_graph.png`

### `update_readme_stats.py`
- Updates README.md with latest statistics
- Inserts/updates the statistics section automatically
- Includes graph and total counts

## Setup

### 1. Create a Personal Access Token (PAT)
1. Go to GitHub Settings → Developer settings → Personal access tokens → Tokens (classic)
2. Generate new token with permissions:
   - `repo` (for private repos) or `public_repo` (for public repos)
   - `gist` (to create/update Gist)

### 2. Add Secrets to Repository
1. Go to repository Settings → Secrets and variables → Actions
2. Add the following secrets:
   - `GITHUB_TOKEN` (automatically available, no setup needed)
   - `GIST_ID` (will be auto-generated on first run, then add manually)

### 3. First Run
1. Trigger workflow manually: Actions → Update Repository Stats → Run workflow
2. Check the logs for the generated `GIST_ID`
3. Add `GIST_ID` as a repository secret (optional, for persistence)

## How It Works

```
┌─────────────────────────────────────────────────────────┐
│ GitHub Actions (Daily at 9:00 AM JST)                  │
└─────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────┐
│ 1. Fetch current traffic stats (past 14 days)          │
│    - Views per day                                      │
│    - Clones per day                                     │
└─────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────┐
│ 2. Load historical data from Gist                      │
│    - Merge with current data                            │
│    - Accumulate totals                                  │
└─────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────┐
│ 3. Generate graph (matplotlib)                          │
│    - Time-series chart                                  │
│    - Save to docs/stats_graph.png                       │
└─────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────┐
│ 4. Update README.md                                     │
│    - Embed graph                                        │
│    - Show totals                                        │
└─────────────────────────────────────────────────────────┘
                          ↓
┌─────────────────────────────────────────────────────────┐
│ 5. Commit and push changes                              │
└─────────────────────────────────────────────────────────┘
```

## Dependencies

```bash
pip install requests matplotlib pandas
```

## Manual Testing

```bash
# Set environment variables
export GITHUB_TOKEN="your_token"
export GITHUB_REPOSITORY="BonoJovi/KakeiBonByRust"
export GIST_ID="your_gist_id"  # Optional

# Run scripts
python scripts/fetch_stats.py
python scripts/generate_stats_graph.py
python scripts/update_readme_stats.py
```

## Notes

- GitHub API only provides the last 14 days of traffic data
- Gist stores accumulated historical data indefinitely
- The workflow runs daily to capture all data points
- Use `[skip ci]` in commit messages to avoid triggering other workflows
