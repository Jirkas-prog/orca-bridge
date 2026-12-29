// An offline UI Automation fixture for the Rust adapter. Does not use any
// printer API or launch other applications. "Send" is inert text.
using System;
using System.IO;
using System.Web;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;

class OrcaBridgeFixture : Window
{
    readonly StackPanel root = new StackPanel { Margin = new Thickness(18) };
    string name;
    TextBlock Add(string text)
    {
        var label = new TextBlock { Text = text, Margin = new Thickness(4), FontSize = 15 };
        root.Children.Add(label);
        return label;
    }

    void Action(string text, Action next)
    {
        var b = new Button { Content = text, Height = 36, Margin = new Thickness(4) };
        b.Click += delegate { next(); };
        root.Children.Add(b);
    }

    void Overview()
    {
        root.Children.Clear();
        Add(name + ".3mf");
        Add("Compatible Printer");
        Add("Nozzle Diameter");
        Add("PLA");
        Action("Print", delegate { Options("A4", false); });
    }

    void Options(string slot, bool popup)
    {
        root.Children.Clear();
        Add(name + ".3mf");
        Add("Send to print");
        Add("Refresh Printers");
        Add("Offline P1S");
        Add("Print Options");
        var group = new GroupBox {
            Background = Brushes.LightGreen, Height = 64, Content = slot + " PLA",
            HorizontalContentAlignment = HorizontalAlignment.Center
        };
        AutomationProperties.SetName(group, slot + " PLA");
        group.MouseLeftButtonDown += delegate { Options(slot, true); };
        root.Children.Add(group);
        Add("Send");
        if (!popup) return;
        Add("AMS-A");
        foreach (var id in new [] { "A1", "A2", "A3", "A4" }) {
            var choice = Add(id);
            choice.Background = Brushes.LightGray;
            choice.MouseLeftButtonDown += delegate { Options(id, false); };
            Add(id == "A1" ? "Empty" : id == "A3" ? "ASA" : "PLA");
        }
        Add("External");
    }

    [STAThread]
    static void Main(string[] args)
    {
        if (args.Length != 1) return;
        var uri = new Uri(args[0]);
        if (uri.Scheme != "bambu-connect" || uri.Host != "import-file") return;
        var fields = HttpUtility.ParseQueryString(uri.Query);
        if (fields.Count != 3 || fields["version"] != "1.0.0" ||
            Path.GetFileName(fields["path"]) != fields["name"] + ".gcode.3mf" ||
            !File.Exists(fields["path"])) return;
        var marker = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "record-only");
        if (File.Exists(marker)) {
            File.WriteAllText(marker + ".txt", fields["path"]);
            return;
        }
        var w = new OrcaBridgeFixture {
            Width = 580, Height = 690, Title = "OrcaBridge offline simulator",
            WindowStartupLocation = WindowStartupLocation.CenterScreen, name = fields["name"]
        };
        w.Content = w.root;
        w.Add("Offline test");
        w.Add(fields["path"]);
        w.Add("Cancel");
        w.Action("Import Gcode 3MF", w.Overview);
        new Application().Run(w);
    }
}
