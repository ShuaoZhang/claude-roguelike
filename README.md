# claude-roguelike

A passive terminal combat game that runs alongside Claude Code. Every tool call Claude makes
drives an attack on enemies in a side pane. You work, your AI fights.

```
┌─────────────────────────────┬──────────────────────┐
│                             │ W3  3 killed  1.8k   │
│   Claude Code               │                      │
│   (normal usage)            │   👾    💀           │
│                             │       👾      🗿     │
│   > Editing 3 files...      │   ▒▒   *-12          │
│   > Running tests...        │              👾      │
│                             │                      │
│                             │ [ATK] Precision Edit │
│                             │ · [DMG] Heavy Hands  │
└─────────────────────────────┴──────────────────────┘
```

- **Zero distraction by default** — when you're not playing, the binary doesn't run, hooks are not installed.
- **Strictly observational** — Claude is instructed (via `~/.claude/CLAUDE.md`) to never make extra tool calls to grind the game. Your real work is the only thing that drives combat. If Claude wouldn't have done it for the task at hand, it won't do it for the score.
- **Card upgrades via Claude** — when the game offers cards, Claude pauses and asks you to pick via `AskUserQuestion`. No keyboard input to the game required.
- **CC-native mechanics** — cards include token-themed (Token Surge, Compactor), agent-themed (Hive Mind, Recursive Strike), and tool-specific (Architect, TDD Master) effects.

---

## Install

Requires Rust (`cargo --version`) and a Unix-like OS (macOS / Linux).

```bash
git clone <repo>           # or however you obtain the source
cd claude-roguelike
cargo build --release
./target/release/claude-roguelike setup
```

`setup` writes a small block into `~/.claude/CLAUDE.md` so Claude knows how to handle card-selection prompts. It **does not** install hooks or affect Claude Code's runtime — those are added only when you launch a game.

## Play

In a side terminal pane (or a `tmux split-window -h`), run:

```bash
./target/release/claude-roguelike play
```

That's it. As long as the game is running:
- It installs PostToolUse + Notification hooks into `~/.claude/settings.json` (auto-removed on exit).
- Each Claude tool call dispatches an attack on the nearest enemy.
- When you clear enough waves to earn a card, Claude will ask you to pick via a prompt; the game waits.

Press `q` (or `Esc`) in the game pane to quit. Stats and high scores are saved to `~/.claude-roguelike/save.json`.

## Uninstall

```bash
./target/release/claude-roguelike uninstall
```

Removes the CLAUDE.md block and any leftover hooks from `~/.claude/settings.json`. Your other settings are untouched.

## Quick reference

| Command | What it does |
|---------|--------------|
| `claude-roguelike setup` | Install user-level CLAUDE.md block (run once) |
| `claude-roguelike play` | Launch the game TUI; installs and removes hooks for its lifetime |
| `claude-roguelike stats` | Show lifetime stats and high scores |
| `claude-roguelike uninstall` | Remove all traces from `~/.claude/` |
| `claude-roguelike event card-pick --index=N` | Internal — called by Claude after the user picks a card |

## How cards work

Your first pick is always one of 8 **attack-unlock** cards. Until you pick one, **no tool call deals any damage**. Pick the unlock that matches the tools you use most:

| Card | Effect |
|------|--------|
| Scout's Eye | Read attacks deal 1 dmg |
| Precision Edit | Edit attacks deal 3 dmg |
| Creator's Hammer | Write attacks deal 5 dmg |
| Shell Lightning | Bash attacks deal 2 dmg (10 if tests/build pass) |
| Pattern Pulse | Grep / Glob deal 1 dmg |
| Summoner | Agent spawns a 2 dmg/tick companion |
| Meteor Caller | WebFetch / WebSearch deal 8 dmg |
| Idle Hands | Auto-attack 1 dmg every 2 seconds |

After clearing every 3 waves, the game offers 3 more cards — usually upgrades, occasionally another attack unlock. See [docs/DESIGN.md](docs/DESIGN.md) for the full card pool and effects.

## Troubleshooting

**Hook output doesn't appear / Claude doesn't ask about cards.**
The PostToolUse hook is registered as `asyncRewake` and waits up to 12 seconds after each tool call for a card file to appear. If nothing happens, check:
- `cat /tmp/claude-roguelike-cards.json` — does the file actually exist?
- `cat ~/.claude/settings.json` — is the hook present? (only present while `play` is running)
- Did you start the game (`claude-roguelike play`)? Hooks are not installed at `setup` time.

**Game pane shows nothing happening when I use tools.**
Make sure the game is the most recently launched `play` instance — Unix socket is fixed at `/tmp/claude-roguelike.sock` and only one game listens at a time. Restart with `claude-roguelike play` after killing any older instances.

**I want to uninstall everything immediately.**
Run `claude-roguelike uninstall`, then optionally delete the binary and `~/.claude-roguelike/` save data.

## See also

- [docs/DESIGN.md](docs/DESIGN.md) — architecture, data flow, current implementation status.
