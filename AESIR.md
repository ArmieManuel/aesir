# Aesir

Aesir is a personal fork of warpdotdev/warp. It is a terminal app that runs fully offline. It makes no contact with Warp's servers, shows no login, and has no cloud features. Claude Code runs inside it as the normal `claude` binary, and signs in through Claude Code's own login. Aesir never reads or stores Claude credentials.

## Repo and branches

Repo: `C:\Users\sebas\terminal-tool\aesir`

Remotes:
- `origin` = github.com/ArmieManuel/aesir (our fork, push allowed)
- `upstream` = warpdotdev/warp (push disabled)
- `zap` = zerx-lab/zap-warp (archived, reference only, push disabled)

Branches:
- `master` mirrors upstream. Keep it untouched except for fast-forwards from upstream.
- `aesir` holds all Aesir work.

## Offline design

- `ChannelConfig::aesir()` (`crates/warp_core/src/channel/aesir.rs`) points every Warp server URL at `http://127.0.0.1:9`. Websockets use `ws://127.0.0.1:9`.
- `ChannelState::is_cloud_disabled()` is true when the app id organization is "aesir". The app id is `AppId::new("dev", "aesir", "Aesir")`.
- `is_forbidden_remote_host()` is a deny-list. It blocks warp.dev, googleapis.com, firebaseio.com, firebaseapp.com, sentry.io and their subdomains, and any host containing "rudderstack". It is enforced in `crates/http_client` and `crates/asset_cache`.
- URL overrides (`SERVER_ROOT_URL`, `WS_SERVER_URL`, `WITH_LOCAL_SERVER`) can only point at loopback in the Aesir build.
- These paths are guarded: GraphQL, Firebase token refresh, session sharing, RudderStack telemetry, crash reporting, autoupdate, GCP token mints, and the changelog fetch.
- Source-scan test: `cargo test -p warp_core --test aesir_no_remote_hosts`. It scans the source for remote hosts. Each hit must be on an allowlist with a reason: "user-clicked link", "guarded", "guarded elsewhere: <fn>", "inert string", or "not used by aesir binary".

## Where the patches are

Every edit to an upstream file is marked `AESIR:` (`# AESIR:` in scripts). New code lives in new files where possible.

List all patch points:

```
git grep -n "AESIR:"
```

## Build and download

The app is built only in CI. Local builds of the `app/` crate are not supported (laptop disk space). Local `cargo test -p warp_core` and `cargo check -p warp_core` are fine.

Workflow: `.github/workflows/aesir.yml`. It runs on push to `aesir` or by manual dispatch.

Artifacts:
- `aesir-windows`: `aesir-windows.zip`, plus `AesirSetup.exe` if Inno Setup succeeded.
- `aesir-linux`: `Aesir-x86_64.AppImage`.

Download:

```
gh run download -R ArmieManuel/aesir -n aesir-windows
gh run download -R ArmieManuel/aesir -n aesir-linux
```

Check CI status with `gh run list -R ArmieManuel/aesir`.

## Monthly upstream merge

1. Fetch upstream and fast-forward `master`:

   ```
   git fetch upstream
   git switch master
   git merge --ff-only upstream/master
   git push origin master
   ```

2. Merge `master` into `aesir`:

   ```
   git switch aesir
   git merge master
   ```

3. Resolve conflicts at `AESIR:` markers. Keep the Aesir patch unless upstream has changed the same behaviour on purpose.
4. Run `cargo test -p warp_core`. This includes the source-scan test. Any new Warp host in upstream fails it until it is triaged and added to the allowlist with a reason.
5. Push `aesir` to `origin` and check the CI run.
6. Review every patch point with `git grep -n "AESIR:"`.

## Verification checklist

Run this after each CI build and each upstream merge.

- [ ] `cargo test -p warp_core` passes, including `aesir_no_remote_hosts`.
- [ ] CI `aesir` workflow is green on both Windows and Linux.
- [ ] Both artifacts download and the AppImage and installer start.
- [ ] First launch with no data directory: no login screen, no error toast. Aesir does not read Warp's `dev.warp.WarpOss` data folder.
- [ ] No "Sign in" or sign-up prompt in normal terminal use.
- [ ] Warp Drive, Oz, and share session entries are hidden. If reached, nothing happens and no login modal opens.
- [ ] Manual network check (below) passes on both laptops.

## Manual network check

Do this on the Windows laptop and the Ubuntu laptop.

**Important: close and uninstall any Warp OSS build first.** Aesir currently runs on Warp's OSS channel, so on Windows it shares the single-instance mutex `Local\WarpOss_SingleInstance`, the pipe `WarpOss_URI_CHANNEL` and the `warposs` URI scheme with any Warp OSS build. Uninstall every Warp OSS build, including the earlier `warp-oss` CI artifact. Otherwise launching `aesir.exe` may just open a Warp OSS window, and the check would measure the wrong program. A dedicated Aesir channel is planned after Phase 1.

### Windows

1. Install the CI-built `AesirSetup.exe`.
2. Start Resource Monitor, go to Network, and filter on `aesir.exe`. Or run TCPView and filter on `aesir.exe`.
3. Leave Aesir idle for 10 minutes.
4. For the next 10 minutes, open 3 tabs and 2 splits. Run `git status`, `dir`, `wsl ls`, and `claude --version`.
5. Pass criteria:
   - Only loopback (`127.0.0.1`) connections appear.
   - No connection to `*.warp.dev`, Google, RudderStack, or Sentry.
   - No login screen.
   - No error toast.

### Ubuntu

1. Install the CI-built AppImage and start it.
2. In a terminal, run `sudo ss -tpn | grep aesir` in a loop (for example, `watch -n 5 "sudo ss -tpn | grep aesir"`). Or use `nethogs`.
3. Repeat steps 3 to 5 from the Windows check.

### DNS check

This catches lookups that never open a connection you can see.

- Ubuntu: run `sudo tcpdump -n -i any port 53` while using Aesir.
- Windows: run `Clear-DnsClientCache` before starting. After the session, run `Get-DnsClientCache | Where-Object Entry -match 'warp|google|firebase|rudderstack|sentry'`.
- Pass: none of the forbidden hosts appear.

### Claude Code

Run the official, unmodified `claude` binary in an Aesir pane. Sign in through Claude Code's own login. Aesir does not handle the Claude login or store its token.

Phase 1 is done when the user reports a pass on both laptops.

## Herdr (Phase 2)

Herdr is a terminal agent multiplexer. It ships inside Aesir, so there is nothing to install.

- **Bundled, not installed.** CI builds Herdr unmodified from tag `HERDR_TAG` (currently `v0.9.5`), defined once in `.github/workflows/aesir.yml`. The build ships `herdr` / `herdr.exe` and `LICENSE-HERDR` next to `aesir`. Aesir runs only that binary (or `AESIR_HERDR_BIN`, a developer override). It never searches `PATH` and never asks you to install Herdr.
- **License.** Herdr is Apache-2.0, by herdrdev/herdr (https://github.com/herdrdev/herdr). No Herdr code is copied into Aesir; Aesir only calls the `herdr` CLI.
- **Bump the version.** Change the one `HERDR_TAG` line in `.github/workflows/aesir.yml`, push, and check the CI build.
- **Own session.** Aesir uses its own Herdr session, `aesir`. It never touches the default session.
- **Network kept off.** Aesir writes its own config and passes it through `HERDR_CONFIG_PATH`, with `[update] version_check = false` and `manifest_check = false`. The file is written before the Herdr server first starts. Aesir never touches `%APPDATA%\herdr\config.toml`. Never run `herdr update`.
- **On launch.** Aesir starts the Herdr server for session `aesir` in the background if it is not already running. If Herdr is missing it shows "Aesir's agent host is missing; reinstall Aesir." once per launch and carries on.
- **New Claude agent here.** The command palette and the context menu have "New Claude agent here". It starts the official `claude` through `herdr agent start --kind claude` in the current local folder. In a remote session it refuses with "New Claude agent needs a local folder".
- **Agents tab.** The "Agents" tab runs `herdr` against session `aesir`, so it lists the agents and survives closing and reopening Aesir. Inside Herdr, press `ctrl+b q` to leave. Windows has no per-agent attach.
- **Optional: `herdr integration install claude`.** It adds hook entries to `~/.claude/settings.json`, and agents need it to resume after a reboot. Aesir never runs it. If you run it, target the bundled binary.
- **Warp's Claude Code plugin is off.** Warp's own plugin (`claude plugin marketplace add warpdotdev/claude-code-warp`) is never installed or offered in Aesir. It would edit your Claude Code setup and reach Warp's servers. The install chip is hidden and the auto-install paths return early.

## Known gaps

These are known and deferred:
- Aesir runs on Warp's OSS channel for now. On Windows it shares the `Local\WarpOss_SingleInstance` mutex, the `WarpOss_URI_CHANNEL` pipe and the `warposs` URI scheme with any Warp OSS build, so uninstall those before testing. A dedicated Aesir channel is planned after Phase 1.
- Oz and cloud-agent menu entries are still visible.
- Some "sign in" buttons in settings pages remain. They cannot open the login modal.
- Referral, billing, and teams settings pages are not audited.
- The command palette is not audited.
- The first-run theme picker is skipped together with onboarding.
- The window title and visible app name may still say Warp in some places.
- Inno uninstall does not yet remove the data directories.
- The Linux build still uses the `/opt/warpdotdev` prefix.
- There is no macOS build.
- Windows Defender flagged the CI-built `herdr.exe` as `Trojan:Win32/Bearfoos.A!ml`. It is an ML heuristic hit on an unsigned binary; the false-positive report is pending. Herdr's Windows binaries are unsigned.
- Aesir does not run `herdr integration install claude`, so agents do not resume after a reboot until you run it yourself.
