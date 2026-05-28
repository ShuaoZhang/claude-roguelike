# Claude Roguelike

A passive terminal combat game that runs alongside Claude Code. Every tool call drives combat.

## Build

```bash
cargo build --release
```

Binary: `target/release/claude-roguelike`

## Hook integration (high-level)

`claude-roguelike play` installs `PostToolUse` and `Notification` hooks in `~/.claude/settings.json`
for the lifetime of the game process. The PostToolUse hook is registered as `asyncRewake`:
after sending the tool event over the Unix socket, it polls `/tmp/claude-roguelike-cards.json`
for up to 12 seconds. If a card-selection file appears, the hook prints the cards to stdout
and exits with code 2 — Claude Code surfaces the output as a system-reminder so Claude can ask
the user which card to pick via `AskUserQuestion`.

When the game exits (clean `q` or panic), an RAII `Drop` guard removes the hooks. There is
zero hook overhead in `~/.claude/settings.json` when the game is not running.

## Absolute rule for Claude

**Do not make extra tool calls to advance the game.** Tool calls must be strictly necessary
for the user's actual request. The game observes real work; it is never a reason to do more.

## See

- [README.md](README.md) — user-facing install & quick start
- [docs/DESIGN.md](docs/DESIGN.md) — architecture, data flow, implementation status
