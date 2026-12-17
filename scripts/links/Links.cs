// Build this file with the Windows Reader test project in a scratch directory.
// Only query and invoke controls in the fixture process we start.
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Automation;

internal static class Links
{
    private static AutomationElement WaitFor(Process app, string name)
    {
        var clock = Stopwatch.StartNew();
        var seen = "";
        while (clock.Elapsed < TimeSpan.FromSeconds(12))
        {
            app.Refresh();
            if (app.HasExited)
                throw new InvalidOperationException($"Route Book exited with {app.ExitCode} before {name}");
            if (app.MainWindowHandle != IntPtr.Zero)
            {
                try
                {
                    var root = AutomationElement.FromHandle(app.MainWindowHandle);
                    if (root.Current.ProcessId != app.Id)
                        throw new InvalidOperationException("Unexpected window owner");
                    var controls = root.FindAll(TreeScope.Descendants, Condition.TrueCondition)
                        .Cast<AutomationElement>().Where(c => !c.Current.IsOffscreen).ToList();
                    var target = controls.FirstOrDefault(c => c.Current.Name == name);
                    if (target != null) return target;
                    seen = string.Join(", ", controls.Select(c => c.Current.Name));
                }
                catch (ElementNotAvailableException) { }
            }
            Thread.Sleep(50);
        }
        throw new TimeoutException($"Expected {name}. Last window contained {seen}");
    }

    public static int Main(string[] args)
    {
        Console.OutputEncoding = new UTF8Encoding(false);
        string path = Path.GetFullPath(args.Single());
        Process Start(string link)
        {
            var info = new ProcessStartInfo(path) {
                WorkingDirectory = Path.GetDirectoryName(path)!, UseShellExecute = false
            };
            info.ArgumentList.Add("rnkit-routebook://" + link);
            return Process.Start(info) ?? throw new InvalidOperationException("Could not launch Route Book");
        }
        void Stop(Process process)
        {
            if (process.HasExited) return;
            process.CloseMainWindow();
            if (!process.WaitForExit(5000)) process.Kill();
        }
        void Open(string link)
        {
            using var second = Start(link);
            try
            {
                if (!second.WaitForExit(12000) || second.ExitCode != 0)
                    throw new InvalidOperationException($"Activation failed for {link}");
            }
            finally { Stop(second); }
        }
        const string photo = "open/diary/42/%EB%B4%84";
        using var app = Start(photo);
        void Press(string name) => ((InvokePattern)WaitFor(app, name).GetCurrentPattern(InvokePattern.Pattern)).Invoke();
        try
        {
            WaitFor(app, "봄 산책");
            Console.WriteLine("Cold launch passed");
            Open("open/chat");
            WaitFor(app, "Chat list");
            Console.WriteLine("Warm activation passed");
            Press("Diary");
            WaitFor(app, "봄 산책");
            foreach (var link in new[] { photo, "invalid/chat", "open/diary%2F42", "open/denied" })
            {
                Open(link);
                WaitFor(app, "봄 산책");
            }
            Press("Close photo");
            WaitFor(app, "Entry 42");
            Press("Close entry");
            WaitFor(app, "Diary list");
            Open("open/diary/42");
            WaitFor(app, "Entry 42");
            Console.WriteLine("WinUI cold and warm links, refusals, preserved tab and Back passed");
            return 0;
        }
        catch (Exception ex) { Console.Error.WriteLine(ex); return 1; }
        finally { Stop(app); }
    }
}
