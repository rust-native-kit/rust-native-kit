// Exercise the unmodified WinUI app through the Windows accessibility tree.
// No focus changes, cursor movements or machine-wide input injection.
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Windows.Automation;

internal static class Reader
{
    private static AutomationElement WaitForPage(Process app, int page, bool forward)
    {
        var clock = Stopwatch.StartNew();
        var seen = "";
        while (clock.Elapsed < TimeSpan.FromSeconds(15))
        {
            app.Refresh();
            if (app.HasExited)
                throw new InvalidOperationException($"App exited with {app.ExitCode} before page {page}");
            if (app.MainWindowHandle != IntPtr.Zero)
            {
                try
                {
                    var window = AutomationElement.FromHandle(app.MainWindowHandle);
                    if (window.Current.ProcessId != app.Id)
                        throw new InvalidOperationException("Unexpected window owner");
                    var controls = window.FindAll(TreeScope.Descendants, Condition.TrueCondition)
                        .Cast<AutomationElement>().ToList();
                    var buttons = controls.Where(x => x.Current.ControlType == ControlType.Button);
                    var previous = buttons.SingleOrDefault(x => x.Current.Name == "Previous page");
                    var next = buttons.SingleOrDefault(x => x.Current.Name == "Next page");
                    seen = string.Join(", ", controls.Select(x =>
                        $"{x.Current.ControlType.ProgrammaticName} {x.Current.Name} enabled={x.Current.IsEnabled}"));
                    if (previous != null && next != null &&
                        controls.Any(x => x.Current.Name == $"{page} / 12") &&
                        previous.Current.IsEnabled == (page > 1) &&
                        next.Current.IsEnabled == (page < 12))
                        return forward ? next : previous;
                }
                catch (ElementNotAvailableException) { } // WinUI is still mounting.
            }
            Thread.Sleep(50);
        }
        throw new TimeoutException($"Expected page {page}. Last view: {seen}");
    }

    public static int Main(string[] args)
    {
        Console.OutputEncoding = new UTF8Encoding(false);
        var path = Path.GetFullPath(args.Single());
        using var app = Process.Start(new ProcessStartInfo(path) {
            WorkingDirectory = Path.GetDirectoryName(path)!, UseShellExecute = false
        }) ?? throw new InvalidOperationException("Could not start reader");
        try
        {
            for (int step = 0; step < 22; ++step)
            {
                bool forward = step < 11;
                var button = WaitForPage(app, forward ? step + 1 : 23 - step, forward);
                ((InvokePattern)button.GetCurrentPattern(InvokePattern.Pattern)).Invoke();
            }
            WaitForPage(app, 1, true);
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine(ex);
            return 1;
        }
        finally
        {
            if (!app.HasExited)
            {
                app.CloseMainWindow();
                if (!app.WaitForExit(5000))
                    app.Kill();
            }
        }
        Console.WriteLine("Reader passed, all 22 UI Automation actions and both disabled states");
        return 0;
    }
}
