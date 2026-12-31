<img align="right" src="store/orca-bridge/icon.png" width="82" height="82" alt="OrcaBridge logo">

# OrcaBridge

Choose a virtual AMS slot in OrcaSlicer and review the current sliced plate in Bambu Connect before you send it. OrcaBridge is an independent Windows x64 utility for the **Bambu Lab P1S with a 0.4 mm nozzle**.

**[Download OrcaBridge for Windows](https://github.com/Jirkas-prog/orca-bridge/releases/download/v1.3.0/OrcaBridge-Setup.exe)** · [MSI](https://github.com/Jirkas-prog/orca-bridge/releases/download/v1.3.0/OrcaBridge-1.3.0-x64.msi) · [Release and checksums](https://github.com/Jirkas-prog/orca-bridge/releases/tag/v1.3.0) · [Jirka Hub](https://github.com/Jirkas-prog/jirka-store#readme)

[Setup](#set-up-orcabridge) · [Printing](#review-a-plate) · [Tray controls](#tray-controls) · [User guide](docs/USER-GUIDE.md) · [Development](docs/DEVELOPMENT.md)

![Setup checks for OrcaSlicer, Bambu Connect and optional Bambu Studio](docs/setup.png)

## Appearance

OrcaBridge uses a resizable WebView2 manager. Open **Overview** for the local setup checks or **Setup guide** for the individual steps. The separate job review window keeps its native controls. Print approval stays in Bambu Connect. The download and screenshot above refer to the published release.

Open **Settings → Appearance** to follow Windows (the default) or select **Light** or **Dark blue**. The manager and standalone helper share the setting. The panel embedded in OrcaSlicer follows the host theme.

## Set up OrcaBridge

1. In Jirka Hub, select **Install** or **Update** on the OrcaBridge card. You can also use either download above. The installers are unsigned. Compare the SHA-256 with the release before opening a direct download.
2. Open **Start → OrcaBridge**. The six-step guide remembers your progress. Select English or Czech. The installer adds only a Start menu shortcut.
3. Install [OrcaSlicer 2.5.5 for Windows x64](https://github.com/OrcaSlicer/OrcaSlicer/releases/tag/v2.5.5) and [Bambu Connect Beta](https://wiki.bambulab.com/en/software/bambu-connect#download). [Bambu Studio](https://bambulab.com/en/download/studio) is an optional slicer. Connect handles the final review.
4. Open Orca once, enable the original **P1S 0.4** preset and save. Wait for any active print to finish before closing Orca and the standalone helper. In the guide, review the target account and install the included plugin.
5. Start Orca, open **Plugins** beside **File** and enable **OrcaBridge**. Check the helper path, process, thread and pipe permissions before accepting. Keep your original printer profile for monitoring.

## Review a plate

Select **OrcaBridge P1S 0.4**, slice one plate and choose **Print plate**. Pick a virtual tray or **Ext**. The adapter passes the current sliced G-code 3MF and the tray mapping to the Rust helper. It never substitutes another export.

Check the physical printer, plate, bed, nozzle and actual filament in Bambu Connect. Only press **Send** when you want to print. The Orca success indicator covers the local handoff. It cannot verify delivery or print completion.

The four default slots are virtual. They contain no live inventory. Choose 0–16 slots in Settings. Orca's own Config can override this number. For a first check, choose **Import only** and stop before **Send**. The optional tray preselection depends on Connect's interface. If it changes, select a spool manually.

## Tray controls

By default, closing the window exits the manager. OrcaSlicer starts the transfer helper when you print with the bridge profile. You can reopen settings from **Start → OrcaBridge**.

**Show tray icon** and **Start with Windows** are both off by default. If you enable the icon, the manager stays available after you close its window. Left-click the icon to reopen it. Right-click for setup, plugin controls, startup options and Exit.

## Update or uninstall

Run a newer installer with the same Windows account. The manager and the Orca plugin update separately. The local recovery database keeps settings and guide progress across upgrades. Reopening the app never replays a print job. Use **Setup** or **Overview** to review and apply the included plugin while Orca is closed. Review its permissions again if the adapter changed.

Use **Maintenance** to remove only the plugin. To remove the installed manager, use **Settings → Apps → Installed apps → OrcaBridge** with Orca and the helper closed. User settings, backups and local plate copies are retained. The [user guide](docs/USER-GUIDE.md) covers previous ZIP installations and recovery.

## Compatibility and source

Version 1.3.0 targets Windows x64, OrcaSlicer 2.5.5 and Bambu Connect Beta. The manager, helper and setup launcher use Rust. Orca's [printer-agent interface](https://github.com/OrcaSlicer/OrcaSlicer/tree/v2.5.5/src/slic3r/plugin/pluginTypes/printerAgent) loads a small Python adapter using its own interpreter. You do not need a separate Python installation to run the plugin.

Tests cover local fixtures, simulated handoffs and rendered interfaces. A live print has not been validated for this release. OrcaBridge has no direct printer controls and is independent of OrcaSlicer and Bambu Lab. This repository does not include their applications. The release includes third-party notices. No separate open-source license is granted for the original OrcaBridge code.
