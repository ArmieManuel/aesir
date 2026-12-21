# Herdr v0.9.5 on Windows: findings (Task 1) — INCOMPLETE, BLOCKED

Binary tested: CI-built `herdr.exe` (CI run 50873638066), 26,585,600 bytes, run by full path,
session `aesir` for every command. Nothing installed, nothing on PATH.

## BLOCKER: Windows Defender flags and blocks the CI-built binary

Midway through the run (after `status server` worked and the server had been up ~4 s), Defender
detected `herdr.exe` and every later launch failed:

```
Program 'herdr.exe' failed to run: Operation did not complete successfully because the file
contains a virus or potentially unwanted software
```

`Get-MpThreat`: ThreatID 2147731250, **Trojan:Win32/Bearfoos.A!ml**, SeverityID 5, first detected
2026-12-21 9:49 PM local, resource = the scratch `herdr.exe`. The `!ml` suffix means a machine-
learning heuristic (typical false positive for unsigned, freshly built Rust binaries that spawn
processes and open sockets), but it is not confirmed as one. No Defender exclusion was added and
nothing was restored from quarantine: that is the user's call (weakening a security control).

Consequence for the plan, beyond this task: the same binary shipped inside Aesir would be blocked
on this PC (and probably on other Windows PCs) at the moment Aesir tries to start it. The user
must decide before Task 3+ proceed.

## What completed before the block

Fixtures recorded (real stdout, nothing stripped): `version.txt`, `status_server_stopped.txt`,
`status_server_running.txt`, plus extra `status_server_stopped.json`, `status_server_running.json`.

NOT recorded (binary blocked): `workspace_create.json`, `agent_start.json`, `agent_list_two.json`,
`agent_list_empty.json`, and any claude probe.

### Answers so far

| Question | Answer | Evidence |
|---|---|---|
| Version string | `herdr 0.9.5`, exit 0 | `version.txt` |
| Session flag form | `--session aesir` works both before the subcommand (`herdr --session aesir status server`) and after (`herdr status server --session aesir`); env var form not needed | both exit 0, socket path shows `sessions\aesir` |
| Stopped vs running | Exit code is **0 in both cases**. Distinguish by text: first line `status: running` vs `status: not running`; with `--json`: `"running":true` / `"running":false` (`"status":"running"` / `"not_running"`) | fixtures |
| Server survives starting shell exiting? | Yes. Started via a child `powershell -NoProfile -Command "Start-Process ... -ArgumentList '--session','aesir','server' -WindowStyle Hidden"`; that child had exited; `Get-Process herdr` still showed PID 15684 and `status server` reported running after ~4 s | status output above |
| Server startup time | Up and answering within 4 s (log: listening 19:48:55.43Z, "server started" 19:48:56.23Z, i.e. under 1 s) | `herdr-server.log` |
| `status server --json` fields | `status`, `running`, `version`, `protocol`, `capabilities{...}`, `compatible`, `endpoint_compatible`, `socket`, `session`, `restart_needed`, `server_binary_stale` | `status_server_running.json` |
| `agent list` has `--json`? | `herdr agent list --help` shows no options at all (no `--json`); output format unverified (blocked) | help text |
| `workspace create` flags | `--cwd <PATH> --label <TEXT> --env K=V --focus --no-focus` | `workspace create --help` |
| `agent start` | `herdr agent start <NAME> --kind <KIND> --pane <ID> [--timeout <MS>] [-- AGENT_ARG...]`; pane must be at an interactive shell prompt; `claude` is a valid kind | `agent start --help` |
| `C:\` path with spaces accepted by `--cwd`? | NOT VERIFIED (blocked) | — |
| `workspace create` auto-starts a server? | NOT VERIFIED (blocked) | — |
| agent list JSON field paths (name/status/pane id) | NOT VERIFIED (blocked) | — |
| Stop commands | `herdr server stop`, `herdr session stop <name>`, `herdr session delete <name>`; no per-agent stop/close under `agent` (subcommands: list get read send-keys prompt rename focus wait attach start explain); close the workspace with `herdr workspace close` | `--help` |
| Other CLI notes | `herdr session list` lists sessions with name/status/directory/socket (table text). Config at `%APPDATA%\herdr\config.toml` (not created by running the server; env `HERDR_CONFIG_PATH` overrides). Session data under `%APPDATA%\herdr\sessions\aesir\` (sockets, `herdr-server.log`). Also created `%APPDATA%\herdr\.plugins.lock` | filesystem |

Step 3 (spec contradictions): the spec's "Herdr facts" were not available to this agent beyond the
brief, and the core live checks could not run, so no contradiction was judged. The Defender block
itself contradicts the assumption that the CI-built binary is runnable as shipped.

## Network (Step 2b, from source at tag v0.9.5, `--depth 1` clone)

Herdr shells out to `curl` (`src/noninteractive_process.rs::curl_command`); there is no Rust HTTP
client dependency. Every network path:

| # | Where | URL | When it runs | How to turn it off |
|---|---|---|---|---|
| 1 | `src/update.rs` (`auto_update`), spawned in `src/app/mod.rs` ~L586-596 | `https://herdr.dev/latest.json` (stable) or `https://herdr.dev/preview.json`; Homebrew installs also query `https://formulae.brew.sh/api/formula/herdr.json` | In the **server** at startup and then periodically (background). Confirmed live: server log line `checking for updates event="update.check.start"` 0.8 s after start, on default config. Also surfaces product announcements/release notes from the manifest | config.toml `[update]` `version_check = false`. Also skipped when `background_updates` policy is false (test apps only) or in debug builds, neither of which applies to the release binary |
| 2 | `src/detect/manifest_update.rs` (`auto_update`), spawned in `src/app/mod.rs` ~L599-606 | `https://herdr.dev/agent-detection/index.toml` (default; overridable by env `HERDR_AGENT_DETECTION_MANIFEST_CATALOG_URL`) plus the manifests it lists | Server startup, then periodically; downloads agent-detection manifests that change how agent status is detected | config.toml `[update]` `manifest_check = false` |
| 3 | `herdr update [--handoff]` (`src/update.rs`, curl + `powershell` on Windows) | release asset URLs from the manifest | Only when the user/Aesir runs `herdr update` | Never invoke it; `herdr channel set` only edits config |
| 4 | `herdr server update-agent-manifests` | same catalog as #2 | Only on explicit command | Never invoke |
| 5 | `src/remote/attach.rs` (~L2452, L2476) | remote-machine install/attach helpers | Only with `--remote` / `--machine` | Never pass those flags |
| 6 | `src/cli/plugin.rs` | `git clone https://github.com/<owner>/<repo>.git` | Only on `herdr plugin install ...` | Never invoke |
| 7 | `src/app/actions.rs` / OSC handling | URLs in terminal output opened when a user clicks a link | User action in the Herdr UI | n/a |

Switches to ship with Aesir: write `%APPDATA%\herdr\config.toml` (or point `HERDR_CONFIG_PATH` at
an Aesir-owned file before starting the server) containing

```toml
[update]
version_check = false
manifest_check = false
```

Caveat: that config must exist **before** the server starts (a server started without it already
sends request #1/#2 at once), or `herdr server reload-config` must be run, which still leaves a
first-start window. Aesir writing that file into `%APPDATA%\herdr` is not touching `~/.claude`, but
the plan should decide whether it writes the default path or uses `HERDR_CONFIG_PATH`.

Live socket sampling (`Get-NetTCPConnection -OwningProcess`) was NOT done: the server was only up
for a few seconds before the block. The server log line for #1 is the evidence instead; the
connection itself (curl subprocess to herdr.dev) is unobserved.

## Cleanup

Server PID 15684 (started by this task) was stopped; no `herdr.exe` process remains. No claude
probe was started, so no workspace/agent needed cleanup. `%APPDATA%\herdr\sessions\aesir\` remains
(socket stubs + log) from the session run.

## Synthetic fixture

`tests/fixtures/workspace_create.docs.json` is SYNTHETIC, written from the response shape documented
on herdr.dev, not recorded from a real run. Replace it with real output in Task 1b.
