using System.Diagnostics;
using System.IO;
using System.Text.Json;
using System.Windows.Automation;

internal record Measure(int from, int to, double expected, double tolerance);
internal record Step(string action, string value, string? id, Measure? measure);
internal record Plan(Step[] steps);
internal record Reply(string code, int completed, int? matches, List<double> measured)
{
    public string version => Environment.OSVersion.VersionString;
}

internal static class Driver
{
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr window);

    [System.Runtime.InteropServices.StructLayout(System.Runtime.InteropServices.LayoutKind.Sequential)]
    private struct GuiThread
    {
        public uint size, flags;
        public IntPtr active, focus, capture, menu, move, caret;
        public int left, top, right, bottom;
    }

    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr handle, out uint pid);
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern bool GetGUIThreadInfo(uint thread, ref GuiThread info);
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern IntPtr GetAncestor(IntPtr window, uint flag);
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    private static extern bool PostMessageW(IntPtr window, uint msg, IntPtr key, IntPtr data);

    private static bool ReturnToApp(Process app)
    {
        // Address the focused WinUI child on this app's UI thread only.
        // Avoid a global keyboard event, even when another app is active.
        IntPtr root = app.MainWindowHandle;
        var info = new GuiThread { size = (uint)System.Runtime.InteropServices.Marshal.SizeOf<GuiThread>() };
        uint thread = GetWindowThreadProcessId(root, out uint pid);
        if (thread == 0 || pid != app.Id || !GetGUIThreadInfo(thread, ref info) ||
            info.focus == IntPtr.Zero || GetAncestor(info.focus, 2) != root ||
            GetWindowThreadProcessId(info.focus, out uint owner) != thread || owner != pid) return false;
        const int enter = 13;
        return PostMessageW(info.focus, 0x100, enter, 0x001c0001) &&
               PostMessageW(info.focus, 0x101, enter, unchecked((int)0xc01c0001));
    }

    private static double Edge(System.Windows.Rect box, int edge) => edge switch
    {
        0 => box.Left, 1 => box.Top, 2 => box.Right, 3 => box.Bottom,
        _ => throw new InvalidDataException()
    };

    private static PropertyCondition WithId(string? id) =>
        new(AutomationElement.AutomationIdProperty, id);

    private static List<AutomationElement> Visible(AutomationElement window, Condition selector, string? id) =>
        window.FindAll(TreeScope.Descendants, selector).Cast<AutomationElement>()
            .Where(view => !view.Current.IsOffscreen && (id == null || view.Current.AutomationId == id)).ToList();

    private static Reply Run(string binary, Plan plan, string directory)
    {
        var measured = new List<double>();
        Reply Result(string code, int index, int? count = null) => new(code, index, count, measured);
        // Remote shells and service runners can build WinUI apps in
        // session zero, but cannot launch a window for UI Automation.
        using var driver = Process.GetCurrentProcess();
        if (driver.SessionId == 0 || !Environment.UserInteractive)
            return Result("INTERACTIVE_DESKTOP_REQUIRED", 0);
        var path = Path.GetFullPath(binary);
        using var app = Process.Start(new ProcessStartInfo(path)
        {
            WorkingDirectory = Path.GetDirectoryName(path)!, UseShellExecute = false
        }) ?? throw new InvalidOperationException("Could not launch UI host");
        try
        {
            for (int index = 0; index < plan.steps.Length; index++)
            {
                var step = plan.steps[index];
                bool field = step.action is "value" or "fill" or "focused" or "unfocused" or "submit";
                var expected = field ? ControlType.Edit : step.action == "text" ? ControlType.Text : ControlType.Button;
                bool snapshot = step.action == "snapshot";
                Condition selector = snapshot && step.id == null ? Condition.TrueCondition :
                    step.measure != null || snapshot || step.action == "scroll" ? WithId(step.id) : new AndCondition(
                    new PropertyCondition(AutomationElement.ControlTypeProperty, expected),
                    field ? WithId(step.id)
                          : new PropertyCondition(AutomationElement.NameProperty, step.value));
                var clock = Stopwatch.StartNew();
                int count = 0;
                while (true)
                {
                    double? actual = null;
                    app.Refresh();
                    if (app.HasExited) return Result("APP_EXITED", index);
                    try
                    {
                        if (app.MainWindowHandle != IntPtr.Zero)
                        {
                            var window = AutomationElement.FromHandle(app.MainWindowHandle);
                            if (window.Current.ProcessId != app.Id) return Result("ENVIRONMENT", index);
                            var hits = snapshot && step.id == null ? new List<AutomationElement> { window } :
                                Visible(window, selector, step.id);
                            count = hits.Count;
                            if (count > 1) return Result("AMBIGUOUS", index, count);
                            if (snapshot && count == 1)
                            {
                                System.Windows.Rect? crop = step.id == null ? null : hits[0].Current.BoundingRectangle;
                                var file = Path.Combine(directory, $"capture-{index}.png");
                                try
                                {
                                    var failure = Snapshot.Save(app.MainWindowHandle, crop, file).GetAwaiter().GetResult();
                                    if (failure != null) return Result(failure, index, count);
                                }
                                catch (UnauthorizedAccessException) { return Result("PERMISSION", index); }
                                catch (Exception e) { Console.Error.WriteLine(e.GetType().Name); return Result("ENVIRONMENT", index); }
                                break;
                            }
                            if (step.measure is Measure rule)
                            {
                                var anchors = step.value == step.id ? hits : Visible(window, WithId(step.value), step.value);
                                if (anchors.Count > 1) return Result("AMBIGUOUS", index, anchors.Count);
                                if (count == 1 && anchors.Count == 1)
                                {
                                    var box = hits[0].Current.BoundingRectangle;
                                    var origin = anchors == hits ? box : anchors[0].Current.BoundingRectangle;
                                    var dpi = GetDpiForWindow(app.MainWindowHandle);
                                    if (dpi == 0 || box.IsEmpty || origin.IsEmpty) return Result("UNSUPPORTED", index, 1);
                                    double delta = (Edge(box, rule.to) - Edge(origin, rule.from)) * 96 / dpi;
                                    if (!double.IsFinite(delta)) return Result("UNSUPPORTED", index, 1);
                                    actual = delta;
                                    if (Math.Abs(delta - rule.expected) <= rule.tolerance)
                                    {
                                        measured.Add(delta);
                                        break;
                                    }
                                }
                                else count = 0;
                            }
                            else if (count == 1)
                            {
                                if (step.action == "text") break;
                                var control = hits[0];
                                if (step.action == "scroll")
                                {
                                    if (!control.TryGetCurrentPattern(ScrollPattern.Pattern, out var pattern))
                                        return Result("UNSUPPORTED", index, count);
                                    bool vertical = step.value is "up" or "down";
                                    var amount = step.value is "down" or "right" ?
                                        ScrollAmount.LargeIncrement : ScrollAmount.LargeDecrement;
                                    var scroll = (ScrollPattern)pattern;
                                    if (vertical ? !scroll.Current.VerticallyScrollable : !scroll.Current.HorizontallyScrollable)
                                        return Result("UNSUPPORTED", index, count);
                                    try
                                    {
                                        scroll.Scroll(vertical ? ScrollAmount.NoAmount : amount,
                                                      vertical ? amount : ScrollAmount.NoAmount);
                                    }
                                    catch (Exception) { return Result("ACTION", index, count); }
                                    break;
                                }
                                else if (step.action is "focused" or "unfocused" or "submit")
                                {
                                    if (control.Current.HasKeyboardFocus == (step.action != "unfocused"))
                                    {
                                        if (step.action == "submit")
                                        {
                                            if (control.Current.IsPassword) return Result("UNSUPPORTED", index, count);
                                            if (!ReturnToApp(app)) return Result("ACTION", index, count);
                                        }
                                        break;
                                    }
                                }
                                else if (field)
                                {
                                    if (control.Current.IsPassword ||
                                        !control.TryGetCurrentPattern(ValuePattern.Pattern, out var edit))
                                        return Result("UNSUPPORTED", index, count);
                                    var value = (ValuePattern)edit;
                                    if (step.action == "value")
                                    {
                                        if (value.Current.Value.Replace("\r\n", "\n").Replace('\r','\n') == step.value) break;
                                    }
                                    else if (control.Current.IsEnabled && !value.Current.IsReadOnly)
                                    {
                                        try
                                        {
                                            control.SetFocus();
                                            value.SetValue(step.value.Replace("\n", "\r\n"));
                                        }
                                        catch (Exception) { return Result("ACTION", index, count); }
                                        break;
                                    }
                                }
                                else if (control.Current.IsEnabled == (step.action != "disabled"))
                                {
                                    if (step.action == "press")
                                    {
                                        if (!control.TryGetCurrentPattern(InvokePattern.Pattern, out var pattern))
                                            return Result("UNSUPPORTED", index, count);
                                        // The control might disappear during activation. Never
                                        // send a second click if the original outcome is uncertain.
                                        try { ((InvokePattern)pattern).Invoke(); }
                                        catch (Exception) { return Result("ACTION", index, count); }
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    catch (ElementNotAvailableException) { count = 0; }
                    if (clock.Elapsed >= TimeSpan.FromSeconds(14))
                    {
                        if (actual is double distance)
                        {
                            measured.Add(distance);
                            return Result("LAYOUT", index, count);
                        }
                        return Result(count == 0 ? "MISSING" : "STATE", index, count);
                    }
                    Thread.Sleep(50);
                }
            }
            return Result("OK", plan.steps.Length);
        }
        finally
        {
            if (!app.HasExited)
            {
                app.CloseMainWindow();
                if (!app.WaitForExit(5000)) app.Kill();
            }
        }
    }

    public static void Main(string[] args)
    {
        var plan = JsonSerializer.Deserialize<Plan>(File.ReadAllText(args[1]))
                   ?? throw new InvalidDataException("Empty scenario");
        var report = Run(args[0], plan, Path.GetDirectoryName(Path.GetFullPath(args[2]))!);
        File.WriteAllText(args[2], JsonSerializer.Serialize(report));
    }
}
