# claude-roguelike — design & progress

## Vision

A passive ASCII roguelike that runs in a side terminal pane next to Claude Code. Every Claude tool call drives a combat action; the user never interacts with the game directly except to pick upgrade cards (which Claude surfaces via `AskUserQuestion`). The fantasy is *"my AI is killing monsters while it writes my code."*

The game must be:
- **Invisible when not running.** Zero hook overhead, zero process spawns, no auto-launch.
- **Strictly observational.** The game must never cause Claude to do more work than the user actually needs. `~/.claude/CLAUDE.md` includes an absolute rule forbidding tool calls made to advance the game (combo grinding, card hunting, score chasing). If a tool call wouldn't happen for the user's request alone, it must not happen now.
- **Event-driven.** The TUI re-renders only when Claude sends a tool event, picks a card, or shuts down. No autonomous timers or autoattacks unless explicitly unlocked.
- **Non-blocking.** Hooks must not slow Claude. The PostToolUse hook is `asyncRewake` so the tool call returns instantly even while the hook waits for a card-selection prompt.

---

## Architecture

```
┌────────────────────────────────────────────────────────────────────┐
│                        User's terminal                             │
│                                                                    │
│  ┌──────────────────────────┐    ┌──────────────────────────────┐  │
│  │   Claude Code            │    │   claude-roguelike play      │  │
│  │   (one pane)             │    │   (side pane, runs the TUI)  │  │
│  └────────────┬─────────────┘    └──────────────┬───────────────┘  │
│               │                                  │                 │
│               │ PostToolUse hook                 │ ratatui render  │
│               │ (asyncRewake)                    │                 │
│               ▼                                  │                 │
│  ┌──────────────────────────┐                    │                 │
│  │ claude-roguelike event   │                    │                 │
│  │   tool --wait=12         │                    │                 │
│  │ ─ sends JSON over socket │ ──▶ /tmp/claude-roguelike.sock ──▶ ─┤
│  │ ─ polls cards file 12s   │ ◀── /tmp/claude-roguelike-cards.json
│  │ ─ exits 2 on card found  │                                     │
│  └──────────────────────────┘                                     │
└────────────────────────────────────────────────────────────────────┘
```

### Two processes, one socket, one card file.

- **Game process** (`claude-roguelike play`) owns the TUI and the game state. It listens on a Unix domain socket and writes a card-selection JSON to `/tmp/claude-roguelike-cards.json` when it wants the player to pick.
- **Hook process** (`claude-roguelike event tool --wait=12`) runs once per Claude tool call. It sends one JSON line on the socket (fire-and-forget) and then asynchronously waits up to 12 seconds for the card file to appear. If it does, the hook prints the cards to stdout and exits with code 2 so Claude Code wakes the agent with a `system-reminder`.
- **Card pick** (`claude-roguelike event card-pick --index=N`) is invoked by Claude after the user answers `AskUserQuestion`. It sends another socket event so the game can apply the chosen card and start the next wave.

### Hook installation lifecycle

`claude-roguelike play` installs the PostToolUse and Notification hooks into `~/.claude/settings.json` at startup and removes them on exit via an RAII `Drop` guard (`commands/play.rs::HookGuard`). This means:

- When the user is **not** playing, `~/.claude/settings.json` has no claude-roguelike entries — zero overhead per tool call.
- The hooks are registered with the **absolute path** to the running binary, so they work even when `claude-roguelike` is not on `$PATH`.
- If the game crashes ungracefully (SIGKILL), the hooks may be left behind; `claude-roguelike uninstall` (and the next `play` invocation, which re-installs idempotently) cleans them up.

---

## Module layout

```
src/
├── main.rs          # tokio main, dispatches Cli command
├── cli.rs           # clap definitions
├── commands/        # one file per subcommand
│   ├── play.rs      # installs hooks, starts socket server, runs TUI loop
│   ├── event.rs     # fire-and-forget hook subcommands (tool, notify, card-pick)
│   ├── setup.rs     # injects ~/.claude/CLAUDE.md block (no hooks)
│   ├── uninstall.rs # removes CLAUDE.md block + any stale hooks
│   ├── stats.rs     # prints lifetime stats from save.json
│   └── daemon.rs    # legacy daemon-start/stop (kept for manual use; no longer hooked)
├── game/
│   ├── state.rs     # GameState: aggregates everything
│   ├── combat.rs    # tool→attack mapping, execute_attack(...)
│   ├── combo.rs     # combo counter, tiers (NORMAL → GODLIKE)
│   ├── enemies.rs   # 8 enemy types (emoji), spawn grid layout
│   ├── waves.rs     # wave progression, mixed enemy composition
│   ├── cards.rs     # card pool + CardSystem (held / offering / categories)
│   └── scoring.rs   # ScoreTracker
├── tui/
│   ├── app.rs       # ratatui loop, event dispatch, periodic_tick
│   ├── layout.rs    # header / game area / cards panel split
│   ├── header.rs    # wave / kills / score / cards-held / time
│   ├── game_area.rs # enemy grid, damage numbers, boss HP bar, nuke fx
│   ├── cards_panel.rs # bottom strip showing held card chips
│   ├── card_select.rs # popup when offering 3 cards
│   └── session_end.rs # final summary screen
├── net/
│   ├── mod.rs       # GameEvent enum + socket path helper
│   ├── server.rs    # async Unix socket listener (in play.rs's tokio task)
│   └── client.rs    # sync UnixStream::connect (used by hook subcommands)
├── persistence/
│   ├── save.rs      # ~/.claude-roguelike/save.json (SaveData, SessionRecord)
│   └── settings.rs  # ~/.claude/settings.json read/merge/write + hook install
└── terminal/
    └── detect.rs    # detects tmux/kitty/iTerm/WezTerm/Zellij/VSCode env
```

---

## Data flow: a single tool call

1. User asks Claude to do something; Claude calls `Edit("…")`.
2. Claude Code fires the PostToolUse hook → spawns `claude-roguelike event tool --wait=12` in the background (`asyncRewake: true`).
3. Hook connects to `/tmp/claude-roguelike.sock`, writes one JSON line:
   `{"type":"tool","name":"Edit","timestamp":...}`
4. Hook closes the connection (≤ 1 ms) and starts a polling loop: every 150 ms, does `/tmp/claude-roguelike-cards.json` exist?
5. Inside the game process:
   - Socket server pushes the event onto an `mpsc::UnboundedSender<GameEvent>`.
   - TUI's main loop drains the channel, calls `GameState::process_tool_event("Edit", …)`.
   - That records the call, looks up the card-derived effects, applies damage, spawns visuals, and may advance the wave or write the card file.
   - If a card file is written, the *next* iteration of the hook's polling loop (within ≤ 150 ms) sees it.
6. Hook prints the formatted card list to stdout and exits with code 2.
7. Claude Code injects the stdout as a `system-reminder` into the next assistant turn.
8. Claude calls `AskUserQuestion` with the cards as options.
9. User picks → Claude runs `claude-roguelike event card-pick --index=N` → game applies the card, deletes the cards file, starts the next wave.

If no card appears within 12 s, the hook exits 0 silently and nothing reaches Claude. Most tool calls finish this way.

---

## Card system

The card pool is split into two banks.

### Attack-unlock cards (the *first* offering only)

Until the player picks one, **no tool deals damage**. The first card offering is always 3 random picks from this 8-card pool:

| Card | Category | Rarity | Effect |
|------|----------|--------|--------|
| Scout's Eye | ATK | Common | Read → 1 dmg |
| Precision Edit | ATK | Common | Edit → 3 dmg |
| Creator's Hammer | ATK | Common | Write → 5 dmg |
| Shell Lightning | ATK | Common | Bash → 2 dmg (10 if tests/build pass) |
| Pattern Pulse | ATK | Common | Grep/Glob → 1 dmg |
| Summoner | ATK | Uncommon | Agent spawns a 2 dmg/event companion |
| Meteor Caller | ATK | Uncommon | WebFetch/WebSearch → 8 dmg |
| Idle Hands | ATK | Common | Auto-attack 1 dmg every 2 s |

### Upgrade cards (every 3 waves thereafter)

Drawn from a weighted rarity pool (Common 55% → Uncommon 27% → Rare 13% → Legendary 5%). Each offering has a 30% chance per slot to surface an attack-unlock the player doesn't yet own.

| Category | Examples |
|----------|----------|
| DMG | Heavy Hands (+1), Critical Eye (15% × 3), Overkill, Burn, Architect (Edit ×2), Speed Reader (Read AOE), Refactor Streak, TDD Master, Build Cannon (+20), Greenfield, Grep Storm |
| CMB | Momentum (+5 s combo), Unbreakable, Chain Lightning, Aftershock |
| TKN | Token Surge (+1 per 1k tokens), Context Burn, Prompt Cache, Thinking Overhead, Compactor (nuke per 20k) |
| AGT | Hive Mind (+1 per Agent), Subagent Storm, Swarm, Recursive Strike (combo × 3 AOE) |
| META | Gold Rush (+50% score), Necromancer, Marathon, Session Veteran |

Cards already held are excluded from future offerings.

### Token estimation

Claude Code's notification hook doesn't deliver real token counts in a stable format. The game estimates per-tool cost (`state.rs`, `est_tokens`):

```rust
"Read" => 800, "Edit" => 400, "Write" => 600, "Bash" => 300,
"Grep"|"Glob" => 200, "Agent" => 2000, "WebFetch"|"WebSearch" => 1500,
_ => 250,
```

Notify messages are parsed for "Tokens used: N" / "Tokens: N" patterns, falling back to a flat +100 per notify event.

---

## Wave progression

- Wave `N` spawns `floor(2 + N × 1.2)` enemies, capped at 20.
- Enemy HP scales `1.0 + max(0, N − 10) × 0.1`.
- Wave 1–3: slimes only. Wave 4+: + skeletons. Wave 7+: + golems & splitters. Wave 10×: boss wave.
- Card offerings every 3 waves cleared. Boss waves force a Legendary offering.
- Pure event-driven: a wave only advances when the game receives a tool event that kills the last enemy. There is no idle timer.

---

## Implementation status

### Done

- Full TUI render loop with emoji enemies, damage popups, boss HP bar, kill explosions, nuke animation.
- Header (wave / kills / score / cards / duration) and bottom held-cards chip strip.
- Pure event-driven combat — no autonomous game progression.
- 8 attack-unlock cards + 24 upgrade cards across 6 categories.
- CC-themed card effects wired through `bonus_damage` (Token Surge, Hive Mind, Marathon, Prompt Cache, Session Veteran).
- Per-event effects (Subagent Storm AOE, Recursive Strike, Context Burn, Compactor nuke, Speed Reader / Grep Storm AOE, Refactor Streak, TDD Master, Architect / Build Cannon / Greenfield multipliers, Swarm companions, Idle Hands autotick).
- Hook lifecycle: `play` installs PostToolUse (`asyncRewake`, `--wait=12`) + Notification at start, removes on Drop.
- Card-selection push: hook detects the cards file via polling-while-async, exits 2 to wake Claude.
- `~/.claude/CLAUDE.md` injection on `setup`, removal on `uninstall`.
- Save / load lifetime stats (`~/.claude-roguelike/save.json`), high-score list, session record.
- Cross-terminal detection (tmux / kitty / iTerm / WezTerm / Zellij / VSCode) — used by the deprecated `daemon-start` path.

### Partial / rough

- Token tracking is a heuristic; no real Claude Code token meter exists today.
- iTerm/macOS AppleScript split-pane works outside the Claude Code sandbox; doesn't work when invoked from inside the CC sandboxed shell.
- Boss wave logic implemented but lightly tested (no boss-only mechanics beyond HP bar).
- Companion (Summoner / Swarm) attack animation is a single damage popup, no character sprite trail.

### Not started

- npm package (`@claude-roguelike/*` per-platform binaries).
- Homebrew formula.
- Cross-compiled release binaries.
- Daily challenge / global leaderboard.
- Achievement-based card unlocks (the `unlocked_cards` field in `SaveData` exists but is unused).
- Session replay viewer.
- Sound (terminal bell patterns).
- Real-time companion render (Summoner currently exists in state but the dragon emoji is rarely drawn because it's overlapped by enemies).

---

## Filesystem touchpoints

| Path | Purpose | Owner |
|------|---------|-------|
| `/tmp/claude-roguelike.sock` | Unix socket the game listens on | game process (deleted on exit) |
| `/tmp/claude-roguelike-cards.json` | pending card-selection prompt | game writes, hook reads, game deletes on pick |
| `~/.claude/settings.json` | Claude Code hook registration | `play` adds; `Drop` / `uninstall` removes |
| `~/.claude/CLAUDE.md` | Card-handling instructions for Claude | `setup` injects fenced block; `uninstall` removes |
| `~/.claude-roguelike/save.json` | Lifetime stats, high scores | written at end of each `play` session |

The fenced `<!-- claude-roguelike:begin -->` / `<!-- claude-roguelike:end -->` markers around the CLAUDE.md block guarantee that user-authored content above/below is preserved verbatim through both upgrades and uninstall.

---

## Open design questions

- **Should we keep the legacy `daemon-start`/`daemon-stop` commands?** They were originally invoked by the SessionStart/Stop hooks but those hooks are no longer installed. They still work as user-invoked entry points for opening a side pane via the auto-detected terminal. Likely candidates for removal or a `--auto-pane` flag on `play`.
- **Should the hook be `asyncRewake` for *every* PostToolUse, or only when the game is running?** Currently it's always-on when the game is running. The 12-second wait happens for every tool call. This is cheap (just a `sleep` + `stat`) but it does mean the hook process lingers in the background. We could limit it to a poll-once mode if profiling shows churn.
- **First card pick is currently always from the attack pool.** Edge case: if a user only ever uses one tool, their only viable pick is that tool's unlock. We may want to weight the offering toward the user's actual tool mix in the next iteration.
