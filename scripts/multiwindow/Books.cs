// Build in a disposable folder alongside scripts/reader/windows/Reader.csproj.
// Limit all actions to top-level windows owned by the launched test process.
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Automation;

internal static class Books
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    public static int Main(string[] args)
    {
        Console.OutputEncoding = new UTF8Encoding(false);
        if (args.Length != 1 && !(args.Length == 2 && args[1] == "--sizing"))
            throw new ArgumentException("Pass the books executable and optionally --sizing");
        var path = Path.GetFullPath(args[0]);
        using var app = Process.Start(new ProcessStartInfo(path)
        {
            WorkingDirectory = Path.GetDirectoryName(path)!, UseShellExecute = false
        }) ?? throw new InvalidOperationException("Could not launch books");
        var process = new PropertyCondition(AutomationElement.ProcessIdProperty, app.Id);
        List<AutomationElement> Windows() =>
            AutomationElement.RootElement.FindAll(TreeScope.Children, process)
                .Cast<AutomationElement>().Where(w => w.Current.ControlType == ControlType.Window).ToList();
        AutomationElement? Named(string name) =>
            Windows().FirstOrDefault(w => w.Current.Name == name);
        void Wait(string what, Func<bool> ready)
        {
            var clock = Stopwatch.StartNew();
            while (clock.Elapsed < TimeSpan.FromSeconds(10))
            {
                try { if (ready()) return; }
                catch (ElementNotAvailableException) { }
                if (app.HasExited) throw new InvalidOperationException($"App exited with {app.ExitCode} before {what}");
                Thread.Sleep(40);
            }
            throw new TimeoutException($"Expected {what}. Open windows {string.Join(", ", Windows().Select(w => w.Current.Name))}");
        }
        AutomationElement Expect(string window, string label)
        {
            AutomationElement? item = null;
            var match = new PropertyCondition(AutomationElement.NameProperty, label);
            Wait($"{label} in {window}", () =>
            {
                item = Named(window)?.FindAll(TreeScope.Descendants, match)
                    .Cast<AutomationElement>().FirstOrDefault(c => !c.Current.IsOffscreen);
                return item != null;
            });
            return item!;
        }
        void Press(string window, string label) =>
            ((InvokePattern)Expect(window, label).GetCurrentPattern(InvokePattern.Pattern)).Invoke();
        void Close(string name)
        {
            var target = Named(name) ?? throw new InvalidOperationException($"Cannot close {name}");
            ((WindowPattern)target.GetCurrentPattern(WindowPattern.Pattern)).Close();
            if (!app.HasExited) Wait("close of " + name, () => app.HasExited || Named(name) == null);
        }
        try
        {
            const string home = "books";
            if (args.Length == 2)
            {
                void Resize(string name, int width, int height)
                {
                    var window = Named(name) ?? throw new InvalidOperationException($"Missing {name}");
                    var transform = (TransformPattern)window.GetCurrentPattern(TransformPattern.Pattern);
                    if (!transform.Current.CanResize) throw new InvalidOperationException($"Cannot resize {name}");
                    double scale = GetDpiForWindow(window.Current.NativeWindowHandle) / 96.0;
                    transform.Resize(width * scale, height * scale);
                }
                Expect(home, "680 x 460");
                Resize(home, 300, 200);
                Expect(home, "520 x 320");
                Resize(home, 840, 720);
                Expect(home, "760 x 560");
                Press(home, "Constrained");
                Expect("Flexible", "480 x 360");
                Resize("Flexible", 280, 140);
                Expect("Flexible", "360 x 240");
                Resize("Flexible", 740, 520);
                Expect("Flexible", "600 x 400");
                Expect(home, "760 x 560");
                Close("Flexible");
                Press(home, "Fixed");
                Expect("Locked", "396 x 296");
                var fixedWindow = Named("Locked") ?? throw new InvalidOperationException("Missing fixed window");
                var pattern = (WindowPattern)fixedWindow.GetCurrentPattern(WindowPattern.Pattern);
                if (pattern.Current.CanMaximize ||
                    (fixedWindow.TryGetCurrentPattern(TransformPattern.Pattern, out var resizing) &&
                     ((TransformPattern)resizing).Current.CanResize))
                    throw new InvalidOperationException("Locked window allows resizing or maximizing");
                Close("Locked");
                Close(home);
                if (!app.WaitForExit(8000) || app.ExitCode != 0)
                    throw new InvalidOperationException("The final window did not close cleanly");
                Console.WriteLine("WinUI initial, minimum, maximum and fixed content sizes passed on three windows");
                return 0;
            }
            Press(home, "Add page");
            Expect(home, "Pages 1");
            Press(home, "New window");
            Expect("Book 1", "Pages 0");
            Press("Book 1", "Read entry");
            Expect("Book 1", "Entry details");
            Expect(home, "Pages 1");
            Press(home, "Show latest");
            Expect(home, "Activated");
            Press(home, "Close latest");
            Wait("first child to close", () => Named("Book 1") == null);
            Press(home, "Show latest");
            Expect(home, "Already closed");
            Console.WriteLine("Independent window, focus and close passed");

            Press(home, "New window");
            Expect("Book 2", "Pages 0");
            Press(home, "Read entry");
            Expect(home, "Entry details");
            Press("Book 2", "Add page");
            Expect("Book 2", "Pages 1");
            Close(home);
            Press("Book 2", "New window");
            Expect("Book 3", "Pages 0");
            Press("Book 3", "Read entry");
            Press("Book 3", "Back to book");
            Expect("Book 2", "Pages 1");
            Expect("Book 3", "Pages 0");
            Close("Book 3");
            Press("Book 2", "Close latest");
            Expect("Book 2", "Already closed");
            Close("Book 2");
            if (!app.WaitForExit(8000) || app.ExitCode != 0)
                throw new InvalidOperationException("The final window did not close cleanly");
            Console.WriteLine("Reopening, original window close, navigation, stale actions and clean exit passed");
            return 0;
        }
        catch (Exception ex) { Console.Error.WriteLine(ex); return 1; }
        finally
        {
            if (!app.HasExited)
            {
                app.CloseMainWindow();
                if (!app.WaitForExit(2000)) app.Kill();
            }
        }
    }
}
