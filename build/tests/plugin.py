"""No printer, network client or real Connect is used by this test."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import sys
import time
from types import SimpleNamespace
import unittest
import unittest.mock
import zipfile

ROOT = Path(__file__).resolve().parents[2]
BASE = ROOT / "tmp" / "fixture"
EXEC = BASE / "local" / "OrcaBridge"
ROAM = BASE / "roaming"
assert Path(os.environ["LOCALAPPDATA"]).resolve() == EXEC.parent
assert Path(os.environ["APPDATA"]).resolve() == ROAM
assert (EXEC / "record-only").is_file()
assert b"OrcaBridgeFixture.exe" in (EXEC / "OrcaBridge.exe").read_bytes()
assert b"Bambu Connect.exe" not in (EXEC / "OrcaBridge.exe").read_bytes()
sys.modules["orca"] = SimpleNamespace(base=object, plugin=lambda cls: cls,
    printer_agent=SimpleNamespace(PrinterAgentBase=object, AgentInfo=lambda *x: x))
spec = importlib.util.spec_from_file_location("plugin", ROOT / "src/plugin/orca_bridge_plugin_any.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

def configure(busy=False):
    d = ROAM / "OrcaSlicer"
    (d / "log").mkdir(exist_ok=True, parents=True)
    (d / "OrcaSlicer.conf").write_text('{"last_selected_machine":{"bbl":"device12345"}}')
    report = {"print":{"gcode_state":"RUNNING" if busy else "IDLE", "nozzle_diameter":"0.4",
        "ams":{"tray_exist_bits":"e","ams":[{"id":"0","tray":[
            {"id":"1","tray_type":"PLA","tray_color":"0AC56AFF"},
            {"id":"2","tray_type":"ASA","tray_color":"FF973CFF"},
            {"id":"3","tray_type":"PLA","tray_color":"FFF9F2FF"}]}]}}}
    (d / "log/test.log.0").write_text(
        "[info] 2026-03-09 16:39:44.000 dev_id= device12345, printer_name= Offline P1S, con_type= cloud\n"
        "[info] 2026-03-09 16:39:44.000 dev_id=device12345, origin playload=" + json.dumps(report))
    (EXEC / "settings.json").write_text('{"automatic":false,"language":"En"}')

def archive(p, comment, materials=("PLA",)):
    with zipfile.ZipFile(p, 'w') as f:
        filaments=''.join(f'<filament type="{material}"/>' for material in materials)
        f.writestr("Metadata/slice_info.config", '<config><plate><metadata key="nozzle_diameters" value="0.4"/>'+filaments+'</plate></config>')
        f.writestr("Metadata/plate_1.gcode", "; offline fixture " + comment)
    p.with_suffix('.gcode').write_text("; offline")
    p.touch()

class AgentTests(unittest.TestCase):
    def setUp(self):
        configure()
        self.a = mod.BridgeAgent()
        self.a.get_config = lambda: "{}"
        self.events = []
        self.a.set_on_local_message_fn(lambda dev,s:self.events.append(json.loads(s)))
        self.assertEqual(self.a.connect_printer(SimpleNamespace(host=mod.HOST, dev_id=mod.HOST)), 0)
        folder = BASE / "temp/orcaslicer_model/test/instance/Metadata"
        folder.mkdir(exist_ok=True,parents=True)
        self.file = folder / ".100.0.3mf"
        archive(self.file, "REQUESTED")
        archive(folder / ".101.0.3mf","NEWER")
        self.request=SimpleNamespace(filename=str(self.file), dev_id=mod.HOST, print_type="from_normal",
            task_use_ams=True, ams_mapping="[-1,1]",connection_type="lan",project_name="Žlutá kostka")
        self.record = EXEC / "record-only.txt"
        self.record.unlink(missing_ok=True)

    def tearDown(self):
        self.a.disconnect_printer()
        configure()

    def submit(self):
        return self.a.start_local_print(self.request, None, lambda: False)

    def receipt(self):
        for _ in range(60):
            if self.record.exists() and self.record.stat().st_size:
                return Path(self.record.read_text(encoding="utf-8-sig"))
            time.sleep(.05)
        self.fail("Missing offline receipt")

    def test_exact_plate_and_mapping(self):
        self.assertEqual(self.submit(),0)
        copy=self.receipt()
        self.assertTrue(copy.name.startswith("Žlutá kostka_A2_"))
        self.assertEqual(hashlib.sha256(self.file.read_bytes()).digest(),hashlib.sha256(copy.read_bytes()).digest())

    def test_native_config(self):
        self.assertTrue(self.a.has_config_ui())
        self.assertIn("host.saveConfig", self.a.get_config_ui())
        self.assertFalse(self.a.import_only())
        self.a.get_config = lambda: '{"import_only":true}'
        self.assertTrue(self.a.import_only())
        with unittest.mock.patch.object(mod,"bridge",return_value={"ok":True}) as fake:
            self.assertEqual(self.submit(),0)
            self.assertIs(fake.call_args.args[0]["import_only"],True)

    def test_external_is_reviewed_in_connect(self):
        self.request.task_use_ams=False
        self.request.ams_mapping=""
        self.assertEqual(self.submit(),0)
        self.assertIn("_Ext_",self.receipt().name)

    def test_virtual_layouts(self):
        for n in range(17):
            report=json.loads(mod.queue_status(n))["print"]
            ams=report["ams"]
            self.assertEqual(int(ams["tray_exist_bits"],16),(1<<n)-1)
            self.assertEqual(int(ams["ams_exist_bits"],16),(1<<((n+3)//4))-1)
            slots=[(int(u["id"])*4+int(t["id"]),t["tray_type"]) for u in ams["ams"] for t in u["tray"]]
            self.assertEqual(slots,[(i,"") for i in range(n)])
            self.assertEqual(report["vt_tray"]["id"],"255")
            self.assertEqual(report["vt_tray"]["tray_type"],"")
        for v in (None,False,-1,17,99,"1"):
            self.assertEqual(mod.slot_count(v),4)

    def test_manager_default_and_orca_override(self):
        (EXEC/"settings.json").write_text('{"automatic":false,"virtual_slots":6}')
        self.assertTrue(self.a.fetch_filament_info(mod.HOST))
        self.assertEqual(self.events[-1]["print"]["ams"]["tray_exist_bits"],"3F")
        self.a.get_config=lambda:'{"virtual_slots":0}'
        self.assertEqual(self.a.send_message(mod.HOST,'{"pushing":{"command":"pushall"}}',0,0),0)
        self.assertEqual(self.events[-1]["print"]["ams"]["ams"],[])
        self.a.get_config=lambda:'{"virtual_slots":16}'
        self.assertTrue(self.a.fetch_filament_info(mod.HOST))
        self.assertEqual(self.events[-1]["print"]["ams"]["tray_exist_bits"],"FFFF")

    def test_reject_ordinary_send_and_reprint(self):
        self.assertEqual(self.a.start_send_gcode_to_sdcard(self.request,None,None,None),-1)
        self.request.project_name="verify_job"
        self.assertEqual(self.a.start_send_gcode_to_sdcard(self.request,None,None,None),0)
        self.assertEqual(self.a.start_sdcard_print(self.request,None,None),-1)
        self.assertEqual(self.a.start_print(self.request,None,None,None),-1)
        self.assertFalse(self.record.exists())

    def test_ignores_inventory_but_honors_cancel(self):
        self.assertEqual(self.a.start_local_print(self.request,None,lambda:True),-1)
        self.assertFalse(self.record.exists())
        configure(busy=True)
        self.a.get_config=lambda:'{"virtual_slots":16}'
        self.a.fetch_filament_info(mod.HOST)
        for index,material,slot in [(0,"ABS","A1"),(1,"TPU","A2"),(2,"PLA","A3"),(3,"PETG-CF","A4"),(15,"PA6","D4")]:
            self.record.unlink(missing_ok=True)
            archive(self.file,"SYNTHETIC",[material])
            self.request.ams_mapping=json.dumps([index])
            self.assertEqual(self.submit(),0)
            self.assertIn("_"+slot+"_",self.receipt().name)

    def test_multiple_virtual_slots_and_ext(self):
        archive(self.file,"MULTI",["PLA","PETG","ASA"])
        self.request.ams_mapping="[0,-1,-1,3]"
        self.request.ams_mapping_info='[{"ams":0},{"ams":-1},{"ams":255},{"ams":3}]'
        self.assertEqual(self.submit(),0)
        saved=self.receipt()
        self.assertIn("_A1-Ext-A4_",saved.name)
        self.assertEqual(saved.read_bytes(),self.file.read_bytes())

    def test_virtual_target(self):
        self.assertEqual(self.a.get_agent_info()[0],"orcabridge")
        tray=self.events[0]["print"]["ams"]
        self.assertEqual(tray["tray_exist_bits"],"F")
        self.assertEqual(tray["ams"][0]["tray"][1]["tray_type"],"")
        self.request.dev_id="another"
        self.assertEqual(self.submit(),-1)
        self.assertEqual(self.a.send_message(mod.HOST,'{"print":{"command":"pause"}}',0,0),-1)

if __name__=="__main__":
    unittest.main(verbosity=2)
