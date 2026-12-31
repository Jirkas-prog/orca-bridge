# Building and testing

Use a Windows x64 Rust toolchain, Windows SDK resource compiler, WiX 4 CLI, Node.js and PowerShell 7. Install the matching linker and build tools. With the GNU toolchain, build.rs converts app.rc resources using the .NET Framework x64 cvtres tool. Set RC_EXE to the SDK compiler if needed. Install the Rust documentation component or set RUST_COPYRIGHT to the matching toolchain’s COPYRIGHT-library.html. Avoid non-ASCII build paths with GNU linkers by setting an ASCII-only CARGO_TARGET_DIR. Python 3.12 is needed for offline developer tests. Orca supplies its own interpreter for the installed plugin.

The manager hosts its local HTML, CSS and JavaScript from `src/manager/dashboard.*` in WebView2. Keep the matching x64 `WebView2Loader.dll` next to the manager. The job helper retains its native review window. Run `cargo test --release --locked --bin OrcaBridgeManager dashboard_windows -- --ignored` to check the embedded dashboard with fixture data. Set `APP_CAPTURE` to a temporary directory to save the resulting screenshots. To regenerate Windows icon assets from `build/app.svg`, run `node build/render-icon.cjs` with `sharp` available. Copy `build/app.png` to `store/orca-bridge/icon.png` for the catalog.

Run from the root.

    cargo fmt --check
    cargo clippy --locked --release --all-targets -- -D warnings
    cargo test --release --locked
    node build/tests/config.cjs
    ./build/Test-Offline.ps1 -Python python
    cargo build --release --locked
    ./build/Package.ps1 -Target x86_64-pc-windows-gnu

The manager tests create isolated fake installations under tmp. They exercise install, enable, disable, update, repair, remove, reinstall, conflict handling and rollback. Headless egui passes render the Czech and English layouts at 100%, 125%, 150% and 200% scale. The Node test exercises the inline config page with a mock of the host API. No browser is required.

For a migration check through versions 0.2.0, 0.3.0 and 0.4.0, keep the previous releases under archive in folders named by version and run the following after packaging.

    cargo test --release --locked --bin OrcaBridgeManager upgrade_real_release_in_sandbox -- --ignored

The release manifest identifies exactly the Rust helper, Python adapter and P1S preset by SHA-256. The manager reads these entries in memory, checks their identity and never invokes the ZIP installer. The local package can be a stripped ZIP containing the manifest and three payloads. The manager targets the standard per-user OrcaSlicer data directory. It supports explicit account selection for new profiles. Existing duplicate presets block changes. The bundled manager is a separate executable so Windows can replace the helper while the manager stays open.

Use the relevant target triple for the last command. The package script refuses the simulator build, writes SHA-256 checksums and reopens every ZIP entry to compare it with its source. Install from the extracted ZIP or the dist directory.

## Integration contract

- OrcaSlicer v2.5.5 exposes [PrinterAgentBase and PrintParams](https://github.com/OrcaSlicer/OrcaSlicer/blob/v2.5.5/src/slic3r/plugin/pluginTypes/printerAgent/PrinterAgentPluginCapability.cpp). The [print job](https://github.com/OrcaSlicer/OrcaSlicer/blob/v2.5.5/src/slic3r/GUI/Jobs/PrintJob.cpp) can call a verify_job preflight before start_local_print. Only the latter can trigger import, for the matching virtual host and a normal print.
- The Python adapter requests one command and a worker thread. Its heartbeat reports local destination availability to Orca without contacting a printer. Its file descriptors can cause two additional one-time open prompts. It does not forward account data, certificates, device IDs or access codes to the Rust helper.
- Rust receives one JSON line on stdin with op set to snapshot or plate. The snapshot contains the default slot count and the availability of the Connect executable. The bridge does not read printer reports or physical spool data. A plate request includes the explicit path, title, AMS flag and Orca's zero-based mapping. The legacy mapping uses -1 for unused entries and external spools. The adapter recovers the latter from ams_mapping_info or task_use_ams. A single chosen AMS position can be prefilled. The source must have Orca's hidden numeric Metadata file name.
- No local service, network port, credential store or automatic retry is required. The review step remains in Connect. The URI is only for local import. The optional accessibility adapter checks the foreground window, executable, staged file, labels and target before acting. It stops before Send. Revalidate it when Connect changes.

## Virtual slots

The OrcaSlicer 2.5.5 parser in DeviceCore/DevFilaSystem.cpp uses tray_exist_bits for presence. AmsMappingPopupUpdate.cpp presents a loaded slot with an unspecified material as a selectable third-party tray. The adapter publishes a contiguous bit mask, units of at most four trays and vt_tray 255. It deliberately omits material identity. Orca may request confirmation of unknown filament. The offline suite checks all 17 layouts, external selection, mixed assignments, the native setting override, cached data independence and identical 3MF contents. Live Orca and physical printer behavior require separate validation.

## 0.2.0 verification scope

The real signed portable OrcaSlicer 2.5.5 loaded the adapter and the derived P1S preset in a separate data directory. Its virtual connection received a status report. Separate tests exercised the print callbacks with synthetic data, the Rust worker and a local receiver. A WPF simulator also verified tray selection, manual mode and the foreground handoff. The signed, installed Bambu Connect and a physical printer were excluded from end-to-end testing during this run. An on-device test is still needed before treating automatic tray preparation as validated for a specific Connect build.

Keep all test artifacts, local profiles, logs, downloaded development tools and printer content outside release packages. No code signing certificate is bundled.
## Windows packaging and tests

The MSI installs one Start menu shortcut. Packaging checks the decompiled shortcut table. Fresh settings disable the tray and startup, and closing the window exits the process. A saved tray preference takes precedence on upgrade. The native notification window runs on the manager thread. An opted-in tray launch waits for a Windows message without creating a graphics context. A second launcher forwards the open request. The tray preference and the last setup step live in manager.json, separate from the shared handoff settings. The login switch writes a quoted per-user Run command with --startup. The manager ignores this argument if the matching Run entry is absent.

Run the normal release build after offline tests. The packaging script verifies the ZIP and decompiles the MSI to compare the manager, plugin payload, guide and notices. It also builds the Rust bootstrapper and checks that --extract returns the identical MSI. The optional --quiet flag suppresses the prompt and window for managed installations. The setup launcher never grants Orca permissions or starts a print.

The screenshot tests render egui triangles from synthetic data into tmp/previews at several layout sizes. They never capture the user's desktop. The checked-in logo is the app's own build/app.png. Store and README previews use these English test frames. Regenerate them when a visible feature changes. Review all binary metadata and paths, run a secret scan and verify anonymous downloads before updating the catalog.

Publish versioned releases with the MSI, Setup executable, SHA-256 files, ZIP and dependency notices. Keep the root manifest on the default branch. The Windows Store entry uses kind link and the exact OrcaBridge-Setup.exe filename as entryPoint for a verified installer download. Validate it with Store.Index check and run an unseeded live index after publication. Keep the UpgradeCode and per-user data locations stable.
