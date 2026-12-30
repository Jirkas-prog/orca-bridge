# /// script
# requires-python = ">=3.12"
# [tool.orcaslicer.plugin]
# name = "OrcaBridge"
# description = "Virtuální sloty P1S → Bambu Connect. / P1S virtual slots. Review Send in Connect."
# author = "OrcaBridge"
# version = "1.1.0"
# type = "printer-connection"
# ///
"""OrcaSlicer 2.5.5 virtual destination. No printer connection or network socket."""
import json
import os
import subprocess
import threading
import time
import orca

HOST = "orcabridge.invalid"
AGENT = "orcabridge"
COMMAND = [os.path.join(os.environ["LOCALAPPDATA"], "OrcaBridge", "OrcaBridge.exe"), "--orca"]


def bridge(request, cancelled=None):
    """Fixed process permission. Data travels through pipes, never through a shell."""
    if cancelled and cancelled():
        raise InterruptedError()
    body = (json.dumps(request) + "\n").encode()
    with subprocess.Popen(COMMAND, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, creationflags=subprocess.CREATE_NO_WINDOW) as p:
        deadline = time.monotonic() + 55
        try:
            while True:
                try:
                    output, _ = p.communicate(body, timeout=.4)
                    break
                except subprocess.TimeoutExpired:
                    body = None
                    if time.monotonic() >= deadline or (cancelled and cancelled()):
                        raise InterruptedError()
        except BaseException:
            p.kill()
            p.communicate()
            raise
        reply = json.loads(output)
        if p.returncode != 0 or not reply.get("ok"):
            raise ValueError(reply.get("error", "OrcaBridge"))
        return reply


def slot_count(value, default=4):
    return value if type(value) is int and 0 <= value <= 16 else default


def virtual_tray(index):
    # Orca 2.5.5: a present tray without a material is selectable ("?").
    # An empty tray is disabled and a typed one is filtered by the slicer.
    return {"id": str(index), "tray_type": "", "tray_info_idx": "",
            "tray_color": "00000000", "tag_uid": "0000000000000000"}


def queue_status(count):
    # These are virtual positions, not a report about a physical printer.
    count = slot_count(count)
    units = [{"id": str(start // 4),
              "tray": [virtual_tray(i) for i in range(min(4, count - start))]}
             for start in range(0, count, 4)]
    ams = {"ams": units, "ams_exist_bits": format((1 << len(units)) - 1, "X"),
           "tray_exist_bits": format((1 << count) - 1, "X"), "tray_now": "255", "tray_tar": "255"}
    return json.dumps({"print": {"command": "push_status", "msg": 0, "support_mqtt_alive": True,
                        "gcode_state": "IDLE", "ams": ams, "vt_tray": virtual_tray(255),
                        "sdcard": True, "home_flag": 256, "nozzle_diameter": "0.4",
                        "nozzle_type": "stainless_steel", "support_send_to_sd": False}})


def selected_slots(params):
    # Unused materials are -1. V0 also encodes external as -1, but the
    # matching mapping_info entry preserves its actual id (255 or 254).
    if not params.task_use_ams:
        return []
    slots = json.loads(params.ams_mapping or "[]")
    if not isinstance(slots, list) or len(slots) > 64 or any(type(n) is not int for n in slots):
        raise ValueError("OrcaBridge / AMS")
    extra = getattr(params, "ams_mapping_info", "")
    if extra:
        info = json.loads(extra)
        if isinstance(info, list) and len(info) == len(slots):
            for i, item in enumerate(info):
                if slots[i] == -1 and isinstance(item, dict) and item.get("ams") in (254, 255):
                    slots[i] = item["ams"]
    return slots


VERSION = json.dumps({"info": {"command": "get_version", "result": "success",
                               "module": [{"name": "ota", "sw_ver": "00.04.00.00",
                                           "product_name": "OrcaBridge"}]}})


class BridgeAgent(orca.printer_agent.PrinterAgentBase):
    def __init__(self):
        super().__init__()
        self.device = ""
        self.selected = ""
        self.local = self.connection = None
        self.stop = threading.Event()
        self.status = None
        self.default_slots = 4
        self.lock = threading.Lock()

    def get_name(self):
        return "OrcaBridge"

    def has_config_ui(self):
        return True

    def get_config_ui(self):
        return """<style>
        :root{color-scheme:light;--surface:#fff;--ink:#112746;--action:#155fd2;--edge:#7187a5;--focus:#1053b5}
        [data-orca-theme=dark]{color-scheme:dark;--surface:#192333;--ink:#f2f6ff;--action:#154989;--edge:#82a5cc;--focus:#9fceff}
        @media(prefers-color-scheme:dark){
          :root:not([data-orca-theme]){color-scheme:dark;--surface:#192333;--ink:#f2f6ff;--action:#154989;--edge:#82a5cc;--focus:#9fceff}
        }
        body{margin:0;padding:16px;font:14px/1.5 "Segoe UI",sans-serif;background:var(--surface);color:var(--ink)}
        :focus-visible{outline:2px solid var(--focus);outline-offset:2px}
        header{display:flex;justify-content:space-between;align-items:center;font-size:18px}
        label{display:block;font-weight:600;margin:18px 0 8px}
        button,select{font:inherit;background:transparent;color:inherit;border:1px solid var(--edge);
          border-radius:6px;padding:6px 12px;cursor:pointer}
        option{background:var(--surface);color:var(--ink)}
        #save{background:var(--action);color:white;border-color:var(--edge);font-weight:600}
        button:disabled,#save:disabled{color:var(--ink);background:var(--surface);border-style:dashed;cursor:default}
        input{accent-color:#00a269;width:17px;height:17px;vertical-align:middle}
        small{display:block;margin:20px 0 0;padding-top:12px;border-top:1px solid #80808065}
        </style>
        <header><b>OrcaBridge</b><select id="lang" aria-label="Jazyk / Language">
        <option value="Cs">Čeština</option><option value="En">English</option></select></header>
        <label for="slots" id="slotTitle"></label>
        <select id="slots"><option id="inherit" value=""></option></select>
        <p id="layout" style="font-weight:600;line-height:1.7"></p>
        <p id="explain"></p>
        <label><input id="manual" type="checkbox"> <span id="mode"></span></label>
        <p id="note"></p>
        <button id="save"></button> <button id="reset"></button>
        <small id="help"></small>
        <script>
        const el=id=>document.getElementById(id), host=window.orca;
        for(let n=0;n<=16;n++) el('slots').add(new Option(String(n),String(n)));
        function paint(){
          const t=(cs,en)=>el('lang').value==='Cs'?cs:en;
          const preset=host.getContext().scope==='preset';
          el('slotTitle').textContent=t('Počet virtuálních pozic AMS','Virtual AMS slot count');
          el('inherit').textContent=t('Podle správce (výchozí 4)','Use manager (default 4)');
          const count=el('slots').value;
          const preview=count===''?[t('Podle správce','Use manager')]:
            Array.from({length:Number(count)},(_,i)=>'ABCD'[Math.floor(i/4)]+(i%4+1));
          el('layout').textContent=[...preview,t('Ext · externí cívka','Ext · external spool')].join('   /   ');
          el('explain').textContent=t('Pozice s otazníkem přijmou libovolný materiál. Po uložení znovu vyber profil OrcaBridge. Skutečné cívky ověř v Connectu.',
            'Slots marked ? accept any material. Reselect the OrcaBridge profile after saving. Check the real spools in Connect.');
          el('mode').textContent=t('Pouze import do Connectu','Import into Connect only');
          el('note').textContent=el('manual').checked?
            t('Cívku zvolíš ručně v Bambu Connectu.','Choose the tray manually in Bambu Connect.'):
            t('Výběr cívky se řídí nastavením správce.','Tray selection follows the plugin manager settings.');
          el('save').textContent=t('Uložit','Save');
          el('reset').textContent=preset?t('Převzít globální nastavení','Use global settings'):t('Výchozí','Defaults');
          el('help').textContent=t('Tisk vždy potvrdíš v Connectu. Aktualizaci a odinstalaci najdeš ve Windows pod Start → OrcaBridge – Správa doplňku.',
            'Always confirm Send in Connect. For updates and removal, use Windows Start → OrcaBridge – Správa doplňku.');
          for(const id of ['slots','manual','lang','save','reset']) el(id).disabled=!!host.getContext().readOnly;
        }
        host.onConfig(c=>{
          el('slots').value=Number.isInteger(c?.virtual_slots)&&c.virtual_slots>=0&&c.virtual_slots<=16?String(c.virtual_slots):'';
          el('manual').checked=c?.import_only===true;
          el('lang').value=c?.language==='En'?'En':'Cs';paint()});
        el('slots').onchange=el('manual').onchange=el('lang').onchange=paint;
        el('save').onclick=()=>{
          const c={...host.getConfig(),import_only:el('manual').checked,language:el('lang').value};
          if(el('slots').value==='') delete c.virtual_slots;
          else c.virtual_slots=Number(el('slots').value);
          host.saveConfig(c);
        };
        el('reset').onclick=()=>host.restoreDefaults();
        </script>"""

    def configured_slots(self):
        config = json.loads(self.get_config())
        value = config.get("virtual_slots") if isinstance(config, dict) else None
        return slot_count(value, self.default_slots)

    def import_only(self):
        config = json.loads(self.get_config())
        return not isinstance(config, dict) or config.get("import_only", False) is not False

    def get_agent_info(self):
        return orca.printer_agent.AgentInfo(AGENT, "OrcaBridge", "1.1.0", "P1S → Bambu Connect")

    def get_filament_sync_mode(self):
        return orca.printer_agent.FilamentSyncMode.Pull

    def get_camera_stream_mode(self):
        return orca.printer_agent.CameraStreamMode.None_

    def get_user_selected_machine(self):
        return self.selected

    def set_user_selected_machine(self, dev_id):
        self.selected = dev_id
        return 0

    def set_on_local_connect_fn(self, fn):
        self.connection = fn
        return 0

    def set_on_local_message_fn(self, fn):
        self.local = fn
        return 0

    def _accept(self, fn):
        return 0

    set_on_ssdp_msg_fn = set_on_printer_connected_fn = set_on_subscribe_failure_fn = _accept
    set_on_message_fn = set_on_user_message_fn = set_queue_on_main_fn = set_server_callback = _accept

    def start_discovery(self, start, sending):
        # A preset-bound local endpoint, no discovery packet is emitted.
        return True

    def check_cert(self):
        return 0

    def _emit(self, data):
        fn, device = self.local, self.device
        if fn and device:
            fn(device, data)

    def _refresh(self):
        snapshot = bridge({"op": "snapshot"})
        if not snapshot.get("available"):
            return False
        self.default_slots = slot_count(snapshot.get("virtual_slots"))
        self.status = queue_status(self.configured_slots())
        self._emit(self.status)
        return True

    def connect_printer(self, params):
        if params.host.lower() != HOST or params.dev_id != HOST:
            return -1
        self.disconnect_printer()
        self.device = params.dev_id
        try:
            if not self._refresh():
                raise RuntimeError()
            if self.connection:
                self.connection(0, self.device, "0")
            self._emit(VERSION)
            self._emit(self.status)
            self.stop = threading.Event()
            threading.Thread(target=self._heartbeat, args=(self.stop,), daemon=True).start()
            return 0
        except Exception:
            self.disconnect_printer()
            if self.connection:
                self.connection(1, params.dev_id, "OrcaBridge")
            return -1

    def _heartbeat(self, stop):
        # The host expires a local destination without a heartbeat. No polling of a printer.
        while not stop.wait(7):
            if self.status and not stop.is_set():
                self._emit(self.status)

    def disconnect_printer(self):
        self.stop.set()
        self.device = ""
        self.status = None
        return 0

    def fetch_filament_info(self, dev_id, mode=None):
        return dev_id == self.device == HOST and self._refresh()

    def send_message(self, dev_id, msg, qos, flag):
        if dev_id != self.device or not self.status:
            return -1
        request = json.loads(msg)
        if request.get("info", {}).get("command") == "get_version":
            self._emit(VERSION)
        elif request.get("pushing", {}).get("command") in ("pushall", "start"):
            self.status = queue_status(self.configured_slots())
            self._emit(self.status)
        else:
            return -1
        return 0

    send_message_to_printer = send_message

    def start_send_gcode_to_sdcard(self, params, update, cancelled, wait):
        # Orca calls this once as a preflight with no callbacks before a LAN print.
        if (params.project_name == "verify_job" and params.dev_id == self.device == HOST
                and not update and not cancelled and not wait):
            return 0 if self.status else -1
        return -1

    def start_local_print(self, params, update, cancelled):
        if (params.dev_id != self.device or self.device != HOST or params.print_type != "from_normal"
                or params.connection_type != "lan" or not self.lock.acquire(False)):
            return -1
        try:
            if update:
                update(1, 5, "OrcaBridge → Bambu Connect")
            request = {"op": "plate", "path": params.filename, "title": params.project_name,
                       "import_only": self.import_only(),
                       "use_ams": params.task_use_ams, "mapping": selected_slots(params)}
            bridge(request, cancelled)
            if update:
                update(6, 100, "3")
            return 0
        except InterruptedError:
            return -1
        except Exception as error:
            message = str(error) if type(error) is ValueError else "OrcaBridge / Bambu Connect"
            if update:
                update(7, -1, message)
            return -1
        finally:
            self.lock.release()

    def _unsupported(self, *args):
        return -1

    # No cloud retry, ordinary send, reprint, binding, movement or hardware control.
    start_print = start_local_print_with_record = start_sdcard_print = _unsupported
    bind_detect = ping_bind = bind = unbind = _unsupported


@orca.plugin
class OrcaBridge(orca.base):
    def register_capabilities(self):
        orca.request_permissions(process=[subprocess.list2cmdline(COMMAND)], threading=True)
        orca.register_capability(BridgeAgent)
