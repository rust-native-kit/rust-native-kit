// Staged only by the opt-in rnkit-studio-check example. It invokes the
// buttons inside its own process and cannot target another window.
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Media;

namespace Reader;

internal static class CheckStart
{
    [System.Runtime.CompilerServices.ModuleInitializer]
    internal static void OnStart()
    {
        Mark($"Process started. Interactive={Environment.UserInteractive}");
        AppDomain.CurrentDomain.UnhandledException += (_, e) =>
        {
            if (e.ExceptionObject is Exception error)
                Mark($"Unhandled {error.GetType().Name} 0x{error.HResult:X8}");
        };
    }

    internal static bool Mark(string message)
    {
        var path = Environment.GetEnvironmentVariable("RNKIT_STUDIO_WINDOW_REPORT");
        if (!string.IsNullOrEmpty(path)) File.AppendAllText(path, message + Environment.NewLine);
        return true;
    }
}

internal static partial class RnkitApp
{
    static partial void StartWindowCheck()
    {
        ((ReaderApp)Application.Current).CheckWorkspace();
    }
}

public sealed partial class ReaderApp
{
    private readonly bool enteredApplication = CheckStart.Mark("Constructing XAML application");

    private static IEnumerable<DependencyObject> Descendants(DependencyObject root)
    {
        yield return root;
        int count = VisualTreeHelper.GetChildrenCount(root);
        for (int i = 0; i < count; i++)
            foreach (var child in Descendants(VisualTreeHelper.GetChild(root, i)))
                yield return child;
    }

    // Only query controls owned by the temporary window. Automation Invoke
    // alone bypasses clipping, overlays and elements with no hit area.
    static Button? Hit(Window w, Button target, double u = 0.5, double v = 0.5)
    {
        var at = target.TransformToVisual(w.Content).TransformPoint(
            new Windows.Foundation.Point(target.ActualWidth * u, target.ActualHeight * v));
        DependencyObject? obj = VisualTreeHelper.FindElementsInHostCoordinates(at, w.Content).FirstOrDefault();
        while (obj != null)
        {
            if (obj is Button hit) return hit;
            obj = VisualTreeHelper.GetParent(obj);
        }
        return null;
    }

    static void AuditLeft(Window w, SwapChainPanel panel, Button[] buttons, Action<string> log)
    {
        var left = panel.TransformToVisual(w.Content).TransformPoint(default).X;
        var controls = new List<string>();
        foreach (var b in buttons)
        {
            var origin = b.TransformToVisual(w.Content).TransformPoint(default);
            if (origin.X >= left || origin.Y < 40 || !b.IsLoaded || b.ActualWidth < 1 || b.ActualHeight < 1) continue;
            // The repeater retains partially visible and overscan rows. A
            // clipped center outside a scroll viewport isn't a target.
            bool clipped = false;
            for (var p = VisualTreeHelper.GetParent(b); p != null; p = VisualTreeHelper.GetParent(p))
            {
                if (p is not ScrollViewer viewport) continue;
                var center = b.TransformToVisual(viewport).TransformPoint(
                    new Windows.Foundation.Point(b.ActualWidth / 2, b.ActualHeight / 2));
                if (center.Y < 0 || center.Y >= viewport.ActualHeight ||
                    center.X < 0 || center.X >= viewport.ActualWidth) { clipped = true; break; }
            }
            if (clipped) continue;
            if (origin.Y >= w.Content.ActualSize.Y && !new[]{"Box", "Child", "Export"}.Contains(AutomationProperties.GetName(b))) continue;
            var hit = Hit(w,b);
            string status = !b.IsEnabled ? "off" : b == hit ? "ok" : "miss";
            var name = AutomationProperties.GetName(b);
            controls.Add($"LEFT {status} {origin.X:F0},{origin.Y:F0} {b.ActualWidth:F0}x{b.ActualHeight:F0} {name}" +
                (status == "miss" ? " -> " + (hit == null ? "none" : AutomationProperties.GetName(hit)) : ""));
        }
        log(string.Join(Environment.NewLine, controls));
    }

    // The hierarchy uses a virtualized RNKit list. Check its scrolling
    // geometry and row hit tests before invoking the actual WinUI buttons.
    sealed class Sidebar
    {
        int count;
        string? expected, original, last;
        double footerY, panelWidth;
        internal void Run(Window w, SwapChainPanel panel, DependencyObject[] nodes, Button[] buttons,
            HashSet<string> labels, int phase, int waits, Action<string> log, Action next,
            Action<Button> press, Action<bool> stop)
        {
            string Name(Button b) => AutomationProperties.GetName(b);
            Button? Find(string name) => buttons.FirstOrDefault(b => Name(b) == name);
            var list = nodes.OfType<RustNativeKit.RnkitList>().FirstOrDefault();
            if (phase == 13)
            {
                if (list == null && panel.ActualWidth > panelWidth + 400 && waits >= 2)
                    press(Find("Expand viewport")!);
                return;
            }
            if (list == null || (phase == 0 && waits < 9)) return;
            var scroll = list.Scroll;
            var data = (System.Collections.IList)list.Rows.ItemsSource;
            Button? Item(int i) => list.Rows.TryGetElement(i) is UIElement cell
                ? Descendants(cell).OfType<Button>().FirstOrDefault(b => Name(b) is not ("Toggle branch" or "Toggle visibility"))
                : null;
            var box = Find("Box");
            if (box == null && (phase < 9 || phase >= 12)) return;
            double top = box == null ? 0 : box.TransformToVisual(w.Content).TransformPoint(default).Y;
            if (phase == 0)
            {
                count = data.Count;
                panelWidth = panel.ActualWidth;
                footerY = top;
                AuditLeft(w, panel, buttons, log);
                log($"SCROLL items={count} extent={scroll.ExtentHeight} viewport={scroll.ViewportHeight} range={scroll.ScrollableHeight} box={top}");
                if (scroll.ScrollableHeight < 1 || scroll.ViewportHeight < 26 || count < 2)
                    throw new InvalidOperationException("The sidebar check requires a scrolling hierarchy");
                foreach (var name in new[] {"Duplicate", "Delete", "Clear selection", "Child", "Box", "Ball", "Cylinder", "Rect", "Disc", "Group", "Export"})
                {
                    var b = Find(name) ?? throw new InvalidOperationException($"Missing left control {name}");
                    if (!b.IsEnabled || Hit(w,b) != b)
                        throw new InvalidOperationException($"Left control is unavailable {name}");
                }
            }
            if (phase < 7 && Math.Abs(top - footerY) > 1)
                throw new InvalidOperationException("Scrolling displaced the Create panel");
            void Move(double offset)
            {
                log($"SCROLL stage={phase} from={scroll.VerticalOffset} to={offset}");
                scroll.ChangeView(null, offset, null, true);
                next();
            }
            void Select(int index)
            {
                if (Item(index) is not Button b) return;
                expected = "#" + data[index];
                if (phase == 1) last = expected;
                if (phase == 3) original = expected;
                log($"SELECT index={index} id={expected} offset={scroll.VerticalOffset}");
                press(b);
            }
            switch (phase)
            {
                case 0: Move(scroll.ScrollableHeight); break;
                case 1 when scroll.VerticalOffset >= scroll.ScrollableHeight - 1: Select(count-1); break;
                case 2 when expected != null && labels.Contains(expected): Move(0); break;
                case 3 when scroll.VerticalOffset < 1: Select(0); break;
                case 4 when expected != null && labels.Contains(expected): press(Find("Toggle visibility")!); break;
                case 5 when Find("Undo")?.IsEnabled == true: press(Find("Undo")!); break;
                case 6 when Find("Redo")?.IsEnabled == true: press(box!); break;
                case 7 when data.Count == count+1 && labels.Contains($"{count+1} objects"): press(Find("Undo")!); break;
                case 8 when data.Count == count && labels.Contains($"{count} objects") && original != null && labels.Contains(original):
                    press(Find("Play")!); break;
                case 9 when labels.Contains("Game preview") && labels.Contains("Read only") && waits >= 2:
                    if (box != null || Find("Duplicate")?.IsEnabled == true)
                        throw new InvalidOperationException("Preview permits editing");
                    Select(1); break;
                case 10 when expected != null && labels.Contains(expected) && labels.Contains("Scene values"):
                    press(Find("Pause")!); break;
                case 11 when labels.Contains("Paused") && expected != null && labels.Contains(expected):
                    press(Find("Stop preview")!); break;
                case 12 when original != null && labels.Contains(original) && labels.Contains("No prefabs yet"):
                    press(Find("Expand viewport")!); break;
                case 14 when Math.Abs(panel.ActualWidth - panelWidth) < 1 && waits >= 2:
                    if (scroll.ScrollableHeight < 1 || Math.Abs(top - footerY) > 1)
                        throw new InvalidOperationException("Restored sidebar has lost its original bounds");
                    var search = nodes.OfType<TextBox>().First(t => t.PlaceholderText == "Find object or #ID");
                    log($"FILTER {last} after restore {panel.ActualWidth}x{panel.ActualHeight}");
                    search.Text = last!;
                    next(); break;
                case 15 when data.Count == 1 && last == "#" + data[0]:
                    press(Find("Clear search")!); break;
                case 16 when data.Count == count && original != null && labels.Contains(original):
                    press(Find("Child")!); break;
                case 17 when data.Count == count+1: press(Find("Undo")!); break;
                case 18 when data.Count == count && original != null && labels.Contains(original):
                    press(Find("Duplicate")!); break;
                case 19 when data.Count == count+1: press(Find("Delete")!); break;
                case 20 when data.Count == count: stop(true); break;
            }
        }
    }

    // Exercise PreviewKeyDown/Up without sending any desktop-wide keyboard
    // input. GetFocus is local to this thread. Only the QA XAML tree is valid.
    private static class ProbeInput
    {
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        static extern nint GetFocus();
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        static extern int IsChild(nint parent, nint window);
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        static extern uint GetWindowThreadProcessId(nint window, out uint process);
        [System.Runtime.InteropServices.DllImport("user32.dll")]
        static extern int PostMessageW(nint window, uint message, nuint key, nint value);

        internal static void MoveAndJump(Window w, bool down)
        {
            var root = WinRT.Interop.WindowNative.GetWindowHandle(w);
            var target = GetFocus();
            if (target == 0 || (target != root && IsChild(root, target) == 0) ||
                GetWindowThreadProcessId(target, out var pid) == 0 || pid != (uint)Environment.ProcessId)
                throw new InvalidOperationException("No focus inside the RNKit QA window");
            void Key(nuint key, int scan)
            {
                int flags = 1 | (scan << 16) | (down ? 0 : unchecked((int)0xc0000000));
                if (PostMessageW(target, down ? 0x100u : 0x101u, key, flags) == 0)
                    throw new InvalidOperationException("Could not queue key in the RNKit QA window");
            }
            Key(0x44, 0x20); // D
            Key(0x20, 0x39); // Space
        }
    }

    internal void CheckWorkspace()
    {
        var report = Environment.GetEnvironmentVariable("RNKIT_STUDIO_WINDOW_REPORT")
            ?? throw new InvalidOperationException("Start this host through rnkit-studio-check");
        bool characters = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_CHARACTERS") == "1";
        bool bodies = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_BODIES") == "1";
        bool models = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_MODELS") == "1";
        string? routeMode = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_TILE_ROUTE");
        bool floorRoute = routeMode == "3";
        bool tileRoute = floorRoute || routeMode == "1";
        bool tiles = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_TILES") == "1";
        bool sprites = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_SPRITES") == "1";
        bool components = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_COMPONENTS") == "1";
        bool runtime = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_RUNTIME") == "1";
        long pausedAt = 0, keysAt = 0;
        var sidebar = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CHECK_SIDEBAR") == "1" ? new Sidebar() : null;
        bool review = Environment.GetEnvironmentVariable("RNKIT_STUDIO_REVIEW_SCENE") == "1";
        bool camera = Environment.GetEnvironmentVariable("RNKIT_STUDIO_CAMERA_CHECK") == "1";
        int pairs = int.TryParse(Environment.GetEnvironmentVariable("RNKIT_STUDIO_SWITCH_PAIRS"), out var n)
            && n is >= 1 and <= 100 ? n : 6;
        void Log(string message) => File.AppendAllText(report, message + Environment.NewLine);
        Log("WinUI dispatcher ready");
        var timer = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread().CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(220);
        timer.IsRepeating = true;
        int phase = 0, waits = 0;
        bool duringDrag = Environment.GetEnvironmentVariable("RNKIT_STUDIO_DRAG_SWITCH") == "1";
        long nextCheck = 0;
        void OnRendering(object sender, object args)
        {
            // A low priority dispatcher timer can be deferred for the entire
            // drag on a GPU-bound preview. Poll the first switch from the
            // same rendering callbacks as the synthetic drag instead.
            if (phase != 0 || Environment.TickCount64 < nextCheck) return;
            nextCheck = Environment.TickCount64 + 180;
            Advance();
        }
        bool maximize = Environment.GetEnvironmentVariable("RNKIT_STUDIO_MAXIMIZE") == "1";
        void SampleMemory()
        {
            using var p = System.Diagnostics.Process.GetCurrentProcess();
            Log($"Memory phase={phase}, tick={waits}, private={p.PrivateMemorySize64}, working={p.WorkingSet64}, handles={p.HandleCount}");
        }
        void Stop(bool success)
        {
            timer.Stop();
            if (duringDrag) CompositionTarget.Rendering -= OnRendering;
            foreach (var w in windows.Values.ToArray()) w.Close();
            Log(success && windows.Count == 0 ? "PASS" : "FAIL");
            Exit();
        }
        void Advance()
        {
            try
            {
                if (camera && (waits % 5 == 0 || phase > 0 && waits == 0)) SampleMemory();
                if (++waits > (camera && phase == 0 ? 250 : 80)) throw new TimeoutException($"Stage {phase}");
                if (windows.Values.FirstOrDefault() is not Window w) return;
                if (maximize) {
                    var presenter = (Microsoft.UI.Windowing.OverlappedPresenter)w.AppWindow.Presenter;
                    presenter.Maximize();
                    maximize = false;
                    return;
                }
                var nodes = Descendants(w.Content).ToArray();
                var labels = nodes.OfType<TextBlock>().Select(t => t.Text).ToHashSet();
                var buttons = nodes.OfType<Button>().ToArray();
                var panel = nodes.OfType<SwapChainPanel>().FirstOrDefault();
                string Name(Button b) => AutomationProperties.GetName(b);
                long LiveTick() => labels.Select(t => t.StartsWith("Tick ") && long.TryParse(t[5..], out long n) ? n : -1).DefaultIfEmpty(-1).Max();
                bool Has(string label) => labels.Contains(label);
                if (waits == 5 && (!review || phase > 0) || (duringDrag && phase == 0 && waits == 70))
                {
                    Log($"Stage {phase}, panel={panel?.ActualWidth}x{panel?.ActualHeight}, visible={panel?.XamlRoot?.IsHostVisible}");
                    Log("Controls " + string.Join(" ", buttons.Select(Name).Where(s => s.Length > 0).Distinct().Take(140)));
                    Log("Text " + string.Join(" ", labels.Where(s => !string.IsNullOrWhiteSpace(s)).Take(90)));
                }
                if (panel == null || !panel.IsLoaded || panel.ActualWidth <= 0 || panel.ActualHeight <= 0) return;
                if (review && !camera && sidebar == null && phase == 0 && waits == 10)
                    AuditLeft(w, panel, buttons, Log);
                void Click(string name)
                {
                    var b = buttons.FirstOrDefault(b => Name(b) == name && b.IsEnabled);
                    if (b != null) Press(b);
                }
                void Next()
                {
                    phase++;
                    waits = 0;
                }
                void Press(Button b)
                {
                    var name = Name(b);
                    if (((!components && !review && !runtime && sidebar == null && phase is >= 23 and <= 31)
                        || tileRoute || tiles || sprites || bodies || models || characters) && Hit(w,b) != b && waits < 6)
                    {
                        // Exercise the real clipped inspector. Recheck hit testing
                        // on a later layout pass before invoking the control.
                        b.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = false, VerticalAlignmentRatio = 0.5 });
                        return;
                    }
                    if ((sidebar != null || runtime || tileRoute || tiles || sprites || bodies || models || characters || (!components && !review && phase >= 19)) && (!b.IsEnabled || Hit(w,b) != b))
                        throw new InvalidOperationException($"Cannot hit {name} at stage {phase}");
                    var peer = new ButtonAutomationPeer(b);
                    if (peer.GetPattern(PatternInterface.Invoke) is not IInvokeProvider action)
                        throw new InvalidOperationException("Button has no Invoke pattern");
                    Log($"Stage {phase}, {name}, panel={panel.ActualWidth}x{panel.ActualHeight}, scale={panel.CompositionScaleX}");
                    Next();
                    action.Invoke();
                }
                if (tileRoute)
                {
                    bool closed = labels.Any(t => t.Contains(floorRoute ? "outside the floor" : "Goal is blocked"));
                    string field = floorRoute ? "Floor" : "Walls";
                    string surface = floorRoute ? "Upper deck" : "Stone walls";
                    switch (phase)
                    {
                        case 0 when Has("7 objects"): Click(floorRoute ? "Avoid 3D walls" : "Avoid tile walls"); break;
                        case 1: Click(field); break;
                        case 2:
                        case 5:
                            var targets = buttons.Select(Name).Where(n => n.StartsWith("#") && n.Contains("   ")).ToArray();
                            if (targets.Length == 2) {
                                var expected = phase == 2 ? (floorRoute ? "#3   Column" : "#3   Closed gate") : "#2   " + surface;
                                if (!targets.Contains(expected)) throw new InvalidOperationException("Wall picker returned wrong nodes");
                                Click(expected);
                            }
                            break;
                        case 3:
                        case 6: Click("Apply changes"); break;
                        case 4 when closed: Click(field); break;
                        case 7 when !closed && labels.Any(t => t.StartsWith(surface + "   #")): Click("Undo"); break;
                        case 8 when closed: Click("Redo"); break;
                        case 9 when !closed && labels.Any(t => t.StartsWith(surface + "   #")): Click("Save"); break;
                        case 10 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 11 when LiveTick() >= 60: Click("Pause"); break;
                        case 12 when Has("Paused") && Has("Following path"):
                            pausedAt = LiveTick();
                            Click("Step"); break;
                        case 13 when Has("Paused") && waits >= 2:
                            if (LiveTick() != pausedAt+1) throw new InvalidOperationException("Path preview missed Step");
                            Click("Stop"); break;
                        case 14 when !Has("Paused") && Has("7 objects") && !closed: Stop(true); break;
                    }
                    return;
                }
                if (tiles)
                {
                    bool painted = labels.Any(t => t.Contains(" tiles") && !t.StartsWith("0 tiles"));
                    bool boxes = labels.Any(t => t.EndsWith("1 box"));
                    switch (phase)
                    {
                        case 0 when Has("1 object") && Has("image.strata"): Click("Create"); break;
                        case 1: Click("Add 2D tilemap"); break;
                        case 2 when Has("Tile palette") && painted: Click("Undo"); break;
                        case 3 when labels.Any(t => t.StartsWith("0 tiles")): Click("Redo"); break;
                        case 4 when painted: Click("Assign"); break;
                        case 5 when Has("Cols") && Has("Rows"): Click("Collision"); break;
                        case 6 when boxes: Click("Solid"); break;
                        case 7 when labels.Any(t => t.EndsWith("0 boxes")): Click("Solid"); break;
                        case 8 when boxes: Click("Box (U)"); break;
                        case 9 when Has("Box"): Click("Fill (G)"); break;
                        case 10 when Has("Fill"): Click("Erase (D)"); break;
                        case 11 when Has("Erase"): Click("Brush (B)"); break;
                        case 12 when Has("Brush") && waits >= 2: Click("Save"); break;
                        case 13 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 14 when Has("Game preview") && LiveTick() > 0: Click("Pause"); break;
                        case 15 when Has("Paused"):
                            pausedAt = LiveTick();
                            Click("Step"); break;
                        case 16 when Has("Paused") && waits >= 2:
                            if (LiveTick() != pausedAt+1) throw new InvalidOperationException("Terrain preview missed Step");
                            Log($"Live tilemap step {pausedAt} -> {LiveTick()}");
                            Click("Stop"); break;
                        case 17 when Has("Tile palette") && painted && boxes: Stop(true); break;
                    }
                    return;
                }
                if (characters)
                {
                    switch (phase)
                    {
                        case 0 when Has("1 object"): Click("Create"); break;
                        case 1: Click("Add player and floor"); break;
                        case 2 when Has("3 objects"): Click("Undo"); break;
                        case 3 when Has("1 object"): Click("Redo"); break;
                        case 4 when Has("3 objects"): Click("Save"); break;
                        case 5 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 6 when LiveTick() > 0 && Has("Grounded"):
                            keysAt = LiveTick();
                            ProbeInput.MoveAndJump(w, true);
                            Log($"Character D and Space down at {keysAt}");
                            Next();
                            break;
                        case 7:
                            ProbeInput.MoveAndJump(w, false);
                            Next();
                            break;
                        case 8 when Has("Grounded") && LiveTick() > keysAt + 5:
                            var ticks = labels.Where(t => t.StartsWith("Tick "))
                                .Select(t => long.TryParse(t[5..], out long v) ? v : -1)
                                .Where(t => t > keysAt && t < LiveTick()).OrderBy(t => t).ToArray();
                            if (ticks.Length < 2) break;
                            var position = labels.FirstOrDefault(t => {
                                var parts = t.Split("   ");
                                return parts.Length == 3 && parts[2] == "0.00" &&
                                    double.TryParse(parts[0], System.Globalization.NumberStyles.Float,
                                        System.Globalization.CultureInfo.InvariantCulture, out double x) && x > 0.05;
                            });
                            if (position == null) break;
                            Log($"Character motion {position}, jump {ticks[0]}, landing {ticks[1]}");
                            Click("Pause");
                            break;
                        case 9 when Has("Paused") && Has("Grounded"):
                            pausedAt = LiveTick();
                            Click("Step");
                            break;
                        case 10 when Has("Paused") && waits >= 2:
                            if (LiveTick() != pausedAt + 1) throw new InvalidOperationException("Character preview missed Step");
                            Log($"Grounded character step {pausedAt} -> {LiveTick()}");
                            Click("Stop");
                            break;
                        case 11 when Has("3 objects") && !Has("Grounded"): Click("Create"); break;
                        case 12: Click("Add touch controls"); break;
                        case 13 when (Has("5 objects") || Has("6 objects")) && Has("Movement stick"): Click("Undo"); break;
                        case 14 when Has("3 objects"): Click("Redo"); break;
                        case 15 when Has("Movement stick"): Click("Save"); break;
                        case 16 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 17 when LiveTick() > 4: Click("Stop"); break;
                        case 18 when Has("Movement stick"): Stop(true); break;
                    }
                    return;
                }
                if (bodies)
                {
                    switch (phase)
                    {
                        case 0 when Has("1 object"): Click("Create"); break;
                        case 1 when Has("Add patrol"): Click("Next command page"); break;
                        case 2: Click("Add fixed floor"); break;
                        case 3 when Has("2 objects") && Has("Fixed"): Click("Create"); break;
                        case 4 when Has("Add patrol"): Click("Next command page"); break;
                        case 5: Click("Add dynamic ball"); break;
                        case 6 when Has("3 objects") && Has("Dynamic"): Click("Undo"); break;
                        case 7 when Has("2 objects"): Click("Redo"); break;
                        case 8 when Has("3 objects") && Has("Auto fit"): Click("Collider"); break;
                        case 9: Click("Capsule"); break;
                        case 10 when Has("Pending"): Click("Apply changes"); break;
                        case 11 when Has("Capsule") && !Has("Pending"): Click("Save"); break;
                        case 12 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 13 when LiveTick() >= 100 && labels.Any(t => t.StartsWith("Hit · t") && t.Contains("Floor")):
                            Log("Contact " + labels.First(t => t.StartsWith("Hit · t")));
                            Click("Pause");
                            break;
                        case 14 when Has("Paused") && Has("Last"):
                            pausedAt = LiveTick();
                            Click("Step");
                            break;
                        case 15 when Has("Paused") && waits >= 2:
                            if (LiveTick() != pausedAt+1) throw new InvalidOperationException("Physics preview missed Step");
                            Log($"Live body step {pausedAt} -> {LiveTick()}");
                            Click("Stop");
                            break;
                        case 16 when Has("3 objects") && !Has("Last") && Has("Capsule"): Stop(true); break;
                    }
                    return;
                }
                if (models)
                {
                    switch (phase)
                    {
                        case 0 when Has("1 object") && Has("model.azure"): Click("Place"); break;
                        case 1 when Has("2 objects") && Has("model.azure"): Click("Next asset"); break;
                        case 2 when Has("model.jade"): Click("Assign"); break;
                        case 3 when labels.Any(t => t.StartsWith("Assigned model in 3D")): Click("Undo"); break;
                        case 4 when Has("model.azure"): Click("Redo"); break;
                        case 5 when !Has("model.azure") && waits >= 2: Click("Model Clip"); break;
                        case 6: Click("Slide   ·   2.00 s   #1"); break;
                        case 7: Click("Apply changes"); break;
                        case 8 when Has("Slide   ·   2.00 s   #1"): Click("Save"); break;
                        case 9 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 10 when Has("Slide   #1") && LiveTick() > 0: Click("Pause"); break;
                        case 11 when Has("Paused") && Has("Slide   #1"):
                            pausedAt = LiveTick();
                            Click("Step");
                            break;
                        case 12 when Has("Paused") && Has("Slide   #1") && waits >= 2:
                            if (LiveTick() != pausedAt + 1) throw new InvalidOperationException("Model preview missed Step");
                            Log($"Live GLB Slide step {pausedAt} -> {LiveTick()}");
                            Click("Stop");
                            break;
                        case 13 when Has("2 objects") && !Has("Slide   #1"): Stop(true); break;
                    }
                    return;
                }
                if (sprites)
                {
                    switch (phase)
                    {
                        case 0 when Has("1 object") && Has("image.aurora"): Click("Place"); break;
                        case 1 when Has("2 objects") && Has("Orthographic"): Click("Next asset"); break;
                        case 2 when Has("image.lagoon"): Click("Assign"); break;
                        case 3 when labels.Any(t => t.StartsWith("Assigned image in 2D")): Click("Undo"); break;
                        case 4 when Has("image.aurora"): Click("Redo"); break;
                        case 5 when !Has("image.aurora") && waits >= 2: Click("Playback"); break;
                        case 6: Click("Ping-pong"); break;
                        case 7: Click("Apply changes"); break;
                        case 8 when Has("Ping-pong"): Click("Save"); break;
                        case 9 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                        case 10 when Has("Sprite cell") && LiveTick() > 0: Click("Pause"); break;
                        case 11 when Has("Paused") && Has("Sprite cell"):
                            pausedAt = LiveTick();
                            Click("Step");
                            break;
                        case 12 when Has("Paused") && waits >= 2:
                            if (LiveTick() != pausedAt+1) throw new InvalidOperationException("Sprite preview missed Step");
                            Log($"Live sprite step {pausedAt} -> {LiveTick()}");
                            Click("Stop");
                            break;
                        case 13 when Has("2 objects") && !Has("Sprite cell"): Stop(true); break;
                    }
                    return;
                }
                if (runtime)
                {
                    long Tick() => labels.Select(t => t.StartsWith("Tick ") && long.TryParse(t[5..], out long value)
                        ? value : -1).Max();
                    bool playing = (Has("Playing") || Has("Replaying")) && Has("60 Hz simulation")
                        && labels.Any(t => t.EndsWith(" events") && t != "0 events");
                    bool editor = !Has("Project game") && Has("2 objects");
                    bool replay = labels.Any(t => t.StartsWith("walk ") && t.Contains("Loop "));
                    int surfaces = nodes.OfType<SwapChainPanel>().Count(p => p.IsLoaded);
                    if (playing && (surfaces != 2 || nodes.OfType<SwapChainPanel>().All(p => p.ActualWidth < w.Content.XamlRoot.Size.Width * 0.95)))
                        throw new InvalidOperationException("Missing full-width project surface");
                    switch (phase)
                    {
                        case 0 when Has("1 object"): Click("Ball"); break;
                        case 1 when editor:
                            // Only hit-test. Invoking the action would replace the user's clipboard.
                            var copy = buttons.FirstOrDefault(b => Name(b) == "Copy Rust" && b.IsEnabled);
                            if (copy == null || Hit(w,copy) != copy) break;
                            Log($"Copy Rust hit {copy.ActualWidth}x{copy.ActualHeight}");
                            Click("Run game");
                            break;
                        case 2 when editor && labels.Any(t => t.Contains("Expected load failure")): Click("Run game"); break;
                        case 3 when playing: Click("Profiler"); break;
                        case 4 when Has("Live profiler") && labels.Any(t => t.Contains("Game ticks")): Click("120 Hz"); break;
                        case 5 when playing && waits >= 4: Click("Pause game"); break;
                        case 6 when Has("Paused") && waits >= 3 && Tick() > 0: Click("Save trace"); break;
                        case 7 when labels.Any(t => t.StartsWith("Saved target\\")):
                            Log($"Export tick={Tick()}");
                            Click("Dismiss");
                            break;
                        case 8 when labels.Any(t => t.Contains("Game ticks")): Click("Counters"); break;
                        case 9 when Has("Game ticks") && Has(Tick().ToString()): Click("Counters"); break;
                        case 10 when Has("Main CPU p95"): Click("Close profiler"); break;
                        case 11 when Has("Paused") && waits >= 2 && Tick() >= 0:
                            pausedAt = Tick();
                            Click("Step game");
                            break;
                        case 12 when Has("Paused") && waits >= 3:
                            if (Tick() != pausedAt + 1) throw new InvalidOperationException($"Expected one tick from {pausedAt} to {Tick()}");
                            Log($"Fixed step {pausedAt} -> {Tick()}");
                            Click("Resume game");
                            break;
                        case 13 when playing && Tick() > pausedAt + 1: Click("Restart game"); break;
                        case 14 when playing && waits >= 2: Click("Profiler"); break;
                        case 15 when playing && Has("Live profiler"): Click("Input"); break;
                        case 16 when labels.Any(t => t.Contains("different-rate.input.json")): Click("Replay input"); break;
                        case 17 when Has("Playing") && labels.Any(t => t.Contains("uses 60 ticks/s")): Click("Next input"); break;
                        case 18 when labels.Any(t => t.Contains("walk.input.json")): Click("Replay input"); break;
                        case 19 when playing && replay && Has("Live profiler") && Tick() > 30: Click("Pause game"); break;
                        case 20 when Has("Paused") && replay && waits >= 2:
                            pausedAt = Tick();
                            Click("Step game");
                            break;
                        case 21 when Has("Paused") && replay && waits >= 3:
                            if (Tick() != pausedAt + 1) throw new InvalidOperationException($"Replayed step from {pausedAt} to {Tick()}");
                            Log($"Replayed fixed step {pausedAt} -> {Tick()}");
                            Click("Save trace");
                            break;
                        case 22 when labels.Any(t => t.StartsWith("Saved target\\")):
                            Log($"Replay tick={Tick()}");
                            Click("Dismiss");
                            break;
                        case 23 when Has("Paused") && replay: Click("Resume game"); break;
                        case 24 when playing && replay && Tick() > pausedAt + 1: Click("Close profiler"); break;
                        case 25 when playing && replay && !Has("Live profiler") && waits>=3: Click("Profiler"); break;
                        case 26 when playing && replay && Has("Live profiler") && Tick() > pausedAt + 1: Click("Restart game"); break;
                        case 27 when playing && replay && Has("Live profiler"): Click("Input"); break;
                        case 28 when labels.Any(t => t.Contains("walk.input.json")): Click("Live input"); break;
                        case 29 when playing && !replay && Has("Live profiler"): Click("Close profiler"); break;
                        case 30 when playing && !replay && !Has("Live profiler"): Click("Stop game"); break;
                        case 31 when editor && surfaces == 1 && labels.Any(t => t.StartsWith("Project game stopped")):
                            Click("Run game"); break;
                        case 32 when playing: Click("Input"); break;
                        case 33 when labels.Any(t => t.Contains("different-rate.input.json")): Click("Record"); break;
                        case 34 when Has("Recording") && Has("REC") && Tick() > 10:
                            ProbeInput.MoveAndJump(w, true);
                            keysAt = Tick();
                            Next();
                            break;
                        case 35 when Tick() > keysAt + 4:
                            ProbeInput.MoveAndJump(w, false);
                            Next();
                            break;
                        case 36 when Has("Recording") && waits >= 3: Click("Stop game"); break;
                        case 37: Click("Keep take"); break;
                        case 38 when Has("Recording"): Click("Save input"); break;
                        case 39 when Has("Paused") && Has("SAVED") && Has("Copy test") && labels.Any(t => t.Contains("Saved checks/take-001.input.json")):
                            pausedAt = Tick();
                            Log($"Recorded tick={pausedAt}");
                            Click("Replay take");
                            break;
                        case 40 when playing && Tick() >= pausedAt && labels.Any(t => t.Contains("take-001") && t.Contains("Finished")):
                            Click("Stop game");
                            break;
                        case 41 when editor && surfaces == 1: Click("Undo"); break;
                        case 42 when Has("1 object") && surfaces == 1 && waits >= 3: Stop(true); break;
                    }
                    return;
                }
                if (sidebar != null)
                {
                    sidebar.Run(w, panel, nodes, buttons, labels, phase, waits, Log, Next, Press, Stop);
                    return;
                }
                if (review)
                {
                    if (phase == 0 && (camera ? !Has("Camera sequence complete") : waits < 12)) return;
                    if (phase % 2 == 0 && Has("Perspective"))
                    {
                        if (phase == 2 * pairs) Stop(true);
                        else Click("2D");
                    }
                    else if (phase % 2 == 1 && Has("Orthographic")) Click("3D");
                    return;
                }
                switch (phase)
                {
                    case 0 when Has("Perspective") && Has("1 object"): Click("2D"); break;
                    case 1 when Has("Orthographic"): Click("3D"); break;
                    case 2 when Has("Perspective"): Click("Ball"); break;
                    case 3 when Has("2 objects"): Click("Undo"); break;
                    case 4 when Has("1 object"): Click("Redo"); break;
                    case 5 when Has("2 objects"): Click("Save"); break;
                    case 6 when labels.Any(t => t.StartsWith("Saved ")): Click("Play"); break;
                    case 7 when Has("Game preview") && Has("Scene values") && Has("Live values") && LiveTick()>0 && waits >= 3:
                        if (!labels.Any(t => t.StartsWith("Playing   /   ") && t.EndsWith($"   /   tick {LiveTick()}")))
                            throw new InvalidOperationException($"Footer and live inspector disagree at tick {LiveTick()}");
                        Log($"Preview monitoring matches footer at tick {LiveTick()}");
                        Click("Pause");
                        break;
                    case 8 when Has("Paused") && LiveTick() > 0:
                        pausedAt = LiveTick();
                        Click("Step");
                        break;
                    case 9 when Has("Paused") && waits >= 2:
                        if (LiveTick() != pausedAt+1) throw new InvalidOperationException($"Wrong live tick after Step {pausedAt} to {LiveTick()}");
                        Log($"Live selection step {pausedAt} -> {LiveTick()}");
                        Click("Stop");
                        break;
                    case 10 when Has("Perspective") && Has("2 objects") && !Has("Live values"): Click("Reference screen"); break;
                    case 11: Click("Screen · Phone  390 × 844"); break;
                    case 12 when Has("390 × 844"): Click("Rotate reference screen"); break;
                    case 13 when Has("844 × 390"): Click("Toggle safe area and thirds"); break;
                    case 14 when Has("Screen guides hidden"): Click("Toggle safe area and thirds"); break;
                    case 15 when Has("Thirds and sample safe area visible"): Click("Reference screen"); break;
                    case 16: Click("Screen · Free aspect"); break;
                    case 17 when Has("Free aspect") && Has("2 objects"):
                        if (!components) Click("Game setup");
                        else if (Has("Components")) Click("Add");
                        break;
                    case 18 when !components && Has("rnkit game init my-game"):
                        var command = buttons.FirstOrDefault(b => Name(b) == "Copy command" && b.IsEnabled);
                        if (command != null && Hit(w,command) == command) Click("Back to scene");
                        break;
                    case 19 when !components && !Has("Back to scene") && Has("2 objects"):
                        Click("Create"); break;
                    case 20 when !components && Has("Add patrol"): Click("Next command page"); break;
                    case 21 when !components && Has("Add box"): Click("Previous command page"); break;
                    case 22 when !components: Click("Add patrol"); break;
                    case 23 when !components:
                        if (Has("8 objects") && Has("Ping-pong") && labels.Any(t => t.StartsWith("Route   #")))
                            Click("Patrol Route");
                        break;
                    case 24 when !components:
                        var routes = buttons.Select(Name).Where(n => n.StartsWith("#") && n.Contains("   ")).ToArray();
                        if (routes.Length == 1 && routes[0].EndsWith("   Route")) Click(routes[0]);
                        break;
                    case 25 when !components: Click("Patrol At the end"); break;
                    case 26 when !components: Click("Loop"); break;
                    case 27 when !components: Click("Patrol Target"); break;
                    case 28 when !components:
                        var watched = buttons.Select(Name).FirstOrDefault(n => n.StartsWith("#1 "));
                        if (watched != null) Click(watched);
                        break;
                    case 29 when !components:
                        if (Has("Loop") && Has("Pending")) Click("Apply changes");
                        break;
                    case 30 when !components:
                        if (Has("Loop") && !Has("Pending") && labels.Any(t => t.EndsWith("   #1"))) Click("Choose parent");
                        break;
                    case 31 when !components:
                        var choice = buttons.Select(Name).FirstOrDefault(n => n.StartsWith("Move under ") && n.EndsWith(" #1"));
                        if (choice != null) Click(choice);
                        break;
                    case 32 when !components:
                        if (waits >= 3 && !Has("Close parent picker") && Has("Loop")) Click("Undo");
                        break;
                    case 33 when !components && waits >= 2:
                        if (Has("Loop") && !Has("Pending") && labels.Any(t => t.EndsWith("   #1"))) Click("Create");
                        break;
                    case 34 when !components: Click("Add waypoint"); break;
                    case 35 when !components:
                        if (Has("9 objects")) Click("Undo");
                        break;
                    case 36 when !components && Has("8 objects"): Click("Undo"); break;
                    case 37 when !components && Has("8 objects"): Click("Undo"); break;
                    case 38 when !components && Has("2 objects"): Stop(true); break;
                    case 18 when Has("Active"): Click("Active"); break;
                    case 19 when Has("Off"): Click("Role"); break;
                    case 20: Click("Monitor"); break;
                    case 21 when Has("Monitor"): Click("Choose node"); break;
                    case 22:
                        var node = buttons.Select(Name).FirstOrDefault(n => n.StartsWith("#1 "));
                        if (node != null) Click(node);
                        break;
                    case 23: Click("Choose asset"); break;
                    case 24: Click("test.silent"); break;
                    case 25 when Has("Pending"): Click("Apply changes"); break;
                    case 26 when Has("Monitor") && !Has("Pending"): Click("Remove component"); break;
                    case 27: Click("Cancel"); break;
                    case 28 when Has("Monitor"): Click("Remove component"); break;
                    case 29: Click("Remove"); break;
                    case 30 when !Has("Active"): Click("Undo"); break;
                    case 31 when Has("Monitor") && Has("Off"): Click("Save"); break;
                    case 32 when labels.Any(t => t.StartsWith("Saved ")): Stop(true); break;
                }
            }
            catch (Exception e)
            {
                Log(e.GetType().Name + " " + e.Message);
                Stop(false);
            }
        }
        if (duringDrag) CompositionTarget.Rendering += OnRendering;
        timer.Tick += (_, _) => {
            if (duringDrag && phase == 0) OnRendering(this, EventArgs.Empty);
            else Advance();
        };
        timer.Start();
    }
}
