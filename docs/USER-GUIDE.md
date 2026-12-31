# OrcaBridge user guide

## Find a setting

Open the manager from Start. The interface uses the Microsoft Edge WebView2 Runtime. Press **Ctrl+K** to find a page. Use **Overview** to check local applications, **Setup guide** to review each step and **Virtual AMS** to set the number of virtual slots. Spool colors are illustrations. Confirm loaded filament and the selected device in Bambu Connect before sending a job.

## Appearance

Open **Settings → Appearance** to follow Windows (the default) or select **Light** or **Dark blue**. The manager and standalone helper share the setting. The panel embedded in OrcaSlicer follows the host theme.

## First launch

Choose **Install** or **Update** in Jirka Hub. To install manually, run **OrcaBridge-Setup.exe**. It contains the same per-user MSI as the standalone download and opens the guide when setup finishes. If you use the MSI directly, open **OrcaBridge** from Start. Installing the manager leaves a running Orca session alone.

| Step | What to do |
| --- | --- |
| 1 · Preferences | Pick English or Czech. Choose whether to keep the tray icon and start at sign-in. |
| 2 · Applications | Use the official links below. Connect must be in a standard installation folder. Open Orca at least once to create its settings. Select **Refresh** to repeat the checks. |
| 3 · Preset | Enable Bambu Lab P1S with the 0.4 mm nozzle. Wait for any active print to finish. Close Orca and the standalone helper. If there are multiple accounts, choose the correct machine preset folder. |
| 4 · Installation | Review the bundled version and changes, then confirm **Install** or **Update**. The manager backs up replaced files. Enable the plugin if it was disabled. |
| 5 · Permissions | Open Orca again and review the requested permissions. Select the virtual profile and set the number of AMS slots. |
| 6 · Review | Check one plate in Connect. Stop before Send for a dry run. Finishing the guide sends nothing. |

- [OrcaSlicer 2.5.5](https://github.com/OrcaSlicer/OrcaSlicer/releases/tag/v2.5.5) · Choose **Windows installer (x64)**. Local settings confirm that Orca ran at least once. Check its actual version in Help.
- [Bambu Connect Beta](https://wiki.bambulab.com/en/software/bambu-connect#download) · Under **Download**, follow the **Windows** link. Use the default installation folder. Open Connect, sign in if prompted and verify the printer. The manager checks for the executable only.
- [Bambu Studio](https://bambulab.com/en/download/studio) · Optional. Studio can slice models independently. This workflow requires Bambu Connect even if Studio is installed.

You can leave and return to Setup at any time. If the guide cannot find a machine folder, finish Orca's initial setup, save the preset and try again. A single existing OrcaBridge profile takes precedence. If several copies exist, review them manually before continuing.

## Notification area

Open **Start → OrcaBridge** whenever you want to change settings. The installer creates no desktop shortcut. Upgrading from 1.0.0 removes the old installer shortcut from the desktop and keeps saved preferences.

On a new installation, closing the window exits the manager completely. OrcaSlicer launches the transfer helper on demand. Leave **Show tray icon** and **Start with Windows** off for this behavior.

If you enable **Show tray icon**, the manager stays in the notification area after you close its window. Left-click to open the manager. Right-click for the short text menu. **Plugin enabled** reflects local files. When Orca or the helper is running the control is locked. Close them after the current print, then choose the control and confirm the requested change. The manager never closes Orca automatically.

**Start with Windows** is off by default. When enabled it opens the manager at sign-in, silently if **Show tray icon** is on. Clearing the icon option opens Settings so you can still control the manager. The next window close exits it. **Exit manager** ends this session without disabling the plugin. You can reopen it from Start.

## Enable the plugin in OrcaSlicer

On Windows with OrcaSlicer 2.5.5, click the square with three lines immediately to the right of **File**. Choose **Plugins** just above **Help**. Search for OrcaBridge and tick the box to the left of the name. If missing, refresh the list or restart Orca when convenient. Check the permissions requested by the local adapter. Expand the row if its printer connection is disabled separately.

Select OrcaBridge and open **Config**. Choose **Virtual AMS slot count** to override the manager's default. Select **Use manager** to return control to the desktop settings. Choose **Import into Connect only** to pick the AMS tray manually in Connect. Click **Save**. Clearing this box allows the manager's tray preference to take effect. You can also switch the panel language here. The language inside Orca is saved by Orca separately from the desktop manager.

## Windows manager

Open **Start → OrcaBridge** or run **OrcaBridgeManager.exe**. The manager is optional during printing. The standalone app also links to the manager under **Settings** starting with version 0.3.0.

- **Overview** reports the adapter, helper, P1S profile and saved enable flag. These are local files. They cannot establish that the currently running Orca session has loaded the plugin or granted permissions. Press F5 to refresh.
- **Settings** saves the desktop language, default virtual slot count and preselection preference for the next handoff. Folder and watch preferences affect standalone use only.
- **Maintenance** lets you select a local release ZIP from version 0.3.0 onward or reuse the cached package. Use only a trusted build. Confirm its version and SHA-256 digest before installing. Checksums check the contents, not the identity of the publisher. There is no online update feed. This updates the adapter and helper and repairs a missing profile. The manager itself stays in place. A new adapter asks for its own permissions.
- Quit OrcaSlicer and the standalone app before confirming maintenance. The manager does not close either program. It backs up changed files under %LOCALAPPDATA%\OrcaBridge\backups. It refuses to replace unknown executables and edited adapter or profile files.
- **Uninstall** removes the adapter, its permission sidecar, the supplied preset and the helper. Your settings, outbox, other printers, manager and local package stay in place. **Install** is available afterwards. For the MSI version, exit the manager and uninstall OrcaBridge in Windows Installed apps. This removes the managed plugin too if you applied it with this manager. An independent older plugin stays untouched until you upgrade it. If removal is blocked, close Orca after the print, check for locally edited plugin files, and retry. A previous ZIP installation may also have an older manager executable and shortcut. Keep them until migration is complete.

## What the profile does

**OrcaBridge P1S 0.4** is an additional virtual destination. Its host name **orcabridge.invalid** identifies a local adapter. Do not enter a printer address or access code there. No listening service or cloud account is created. Leave the normal Bambu Lab P1S profile available for printer status, camera, storage and control.

Select the bridge profile before slicing. Use **Print plate** for a normal single-plate job. Ordinary **Send** to storage, print-all and reprint from storage are outside this version. Orca may display its usual LAN transfer and success text because the adapter uses the printer-agent API. This confirms only the local handoff. Switching profiles does not transfer a job.

## AMS and final confirmation

The default layout offers **A1, A2, A3, A4 and Ext**. Select a count from 0 to 16. The plugin groups positions into banks of four through D4. The P1S external spool is always present, so zero means Ext only. Save the setting and restart Orca or switch away from the bridge preset and back before opening a new print dialog.

Click the lower half of a filament tile in the print dialog and choose the desired slot. A question mark means the slot accepts any material. Orca can show a warning about unknown filament. Read the warning before continuing. Slot choices are virtual and say nothing about physical availability, color, compatibility or printer readiness. No physical printer selection or log data is required.

The bridge copies the selected plate unchanged. Its filename carries the requested slot, for example A2, Ext or A1-Ext-A4, followed by a short identifier. Unassigned mappings use Connect. Long lists of more than 16 assignments use Multi. An external spool or a multi-material job requires manual confirmation of the mapping in Connect. For a single AMS assignment, optional preselection is attempted only when the matching control and material are available in Connect.

The import URI carries a path and file name. It cannot encode the AMS selection. Optional preselection uses Windows accessibility controls in the foreground English **Bambu Connect (Beta)** window. It recognizes the import of this copy, opens the print options and attempts to select the matching tray. The helper is designed for the layout of 2.7.1-beta.12. Login, a changed dialog, switching windows or a mismatch can leave setup incomplete. If necessary, manually choose **Import Gcode 3MF**, **Print** and the AMS tray in Connect. The bridge never invokes **Send**.

Review all options in Connect. Leveling, timelapse and other printer options follow Connect's own selections. Check the actual printer and material even when an automatic selection was verified. Cancel or close the import to discard a handoff. Canceling in Orca after Connect opens does not retract the copy.

## Optional standalone mode

Open OrcaBridge.exe directly for settings or a manual handoff. Use Ctrl+O or drop a sliced .gcode.3mf file. Choose an AMS bank and press 1–4 for a virtual position, or E for Ext. F5 refreshes local settings. For multi-material work, use the Orca plugin to choose individual positions. The standalone app leaves multi-material mapping to Connect. Settings include Czech/English, the export folder, automatic loading of newer files and automatic tray preselection. Turn preselection off for import only. This setting also applies to the agent.

Only standalone mode can look for a recent export. A normal project .3mf does not contain a sliced plate. Loading never sends anything. You can close the standalone app at any time.

## Files and removal

- %LOCALAPPDATA%\OrcaBridge contains the helper, optional settings.json and the outbox. Each handoff leaves a local copy. Remove unneeded copies after closing Connect.
- `state.redb` in the same folder holds recovery copies of `manager.json` and `settings.json`. The app imports valid files from earlier versions, including preferences changed by the separately installed helper. If a document is missing or damaged, the app tries its saved copy. Close both programs before backing up these files. Keep them private because they can include local paths.
- Restoring the wizard step, language, tray choices and virtual slot preferences never installs the plugin, sends a job or replays a handoff. The current plugin installation is checked separately.
- The adapter is under %APPDATA%\OrcaSlicer\orca_plugins\orca_bridge_plugin_any.py. The new machine preset is in the selected Orca account's machine directory. The adapter requests one fixed command and one worker thread. Orca may ask separately for unnamed read/write handles used by the process pipes. No full access or network grant is requested.
- If the profile is missing, verify the plugin is enabled in Orca's plugin manager and the P1S 0.4 system preset is enabled. The guide offers a choice of accounts when more than one local machine folder is available. The optional legacy ZIP installer accepts -AccountFolder.
- Select the original printer profile when returning to the normal printer connection.
