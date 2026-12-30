# AI Context Directory

## Structure

```
.ai-context/
├── core/QUICK_REFERENCE.md          # Project status & tech stack
├── development/
│   ├── CONVENTIONS_OVERVIEW.md      # Coding standards (quick)
│   ├── TESTING_STRATEGY.md          # Test approach
│   └── archive/CONVENTIONS_DETAILED.md  # Full conventions
├── architecture/
│   ├── PROJECT_STRUCTURE.md         # Codebase structure
│   └── TAURI_DEVELOPMENT.md         # Tauri-specific notes
├── workflows/I18N_MANAGEMENT.md     # i18n resource management
└── shared/                          # Git submodule (ai-context-shared)
```

## Keeping These Files True

`python3 .claude/skills/docs-sync/scripts/docs_check.py check` checks these files with the rest of the docs: `PROJECT_STRUCTURE.md` must name every source file, and the stack versions in `QUICK_REFERENCE.md` must match `Cargo.toml`. The procedure is the `docs-sync` skill (`.claude/skills/docs-sync/SKILL.md`); KakeiBon's settings are in `docs/docs-sync.json`.

## Shared Submodule

`shared/` → https://github.com/BonoJovi/ai-context-shared

```bash
git submodule update --remote  # Update shared context
```
