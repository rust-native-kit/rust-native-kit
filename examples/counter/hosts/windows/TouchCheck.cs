// Explicit --check --touch only. Drive the same Windows pointer pipeline
// as a touchscreen and refuse to press outside the current test window.
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Point = Windows.Foundation.Point;

internal static class TouchCheck
{
    [StructLayout(LayoutKind.Sequential)]
    private struct Pixel { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)]
    private struct Box { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)]
    private struct Pointer
    {
        public uint Type, Id, Frame, Flags;
        public nint Device, Target;
        public Pixel Position, Physical, Raw, RawPhysical;
        public uint Time, History;
        public int Data;
        public uint Keys;
        public ulong Counter;
        public uint Button;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct Touch
    {
        public Pointer Pointer;
        public uint Flags, Mask;
        public Box Area, RawArea;
        public uint Orientation, Pressure;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool InitializeTouchInjection(uint count, uint feedback);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool InjectTouchInput(uint count, [In] Touch[] frame);
    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool ClientToScreen(nint window, ref Pixel point);
    [DllImport("user32.dll")]
    private static extern nint WindowFromPoint(Pixel point);
    [DllImport("user32.dll")]
    private static extern nint GetAncestor(nint window, uint flags);

    [DllImport("user32.dll")]
    private static extern bool IsIconic(nint window);
    [DllImport("user32.dll")]
    private static extern bool IsWindowVisible(nint window);

    [DllImport("user32.dll")]
    private static extern nint GetForegroundWindow();
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(nint window, out uint id);
    private static bool Owns(nint window)
    {
        GetWindowThreadProcessId(window, out uint id);
        return id == Environment.ProcessId;
    }

    private const uint Down = 0x10000 | 6, Move = 0x20000 | 6, Up = 0x40000, Cancel = Up | 0x8000;
    private static bool ready;

    private static void Submit(Touch[] touches, uint phase)
    {
        for (int i = 0; i < touches.Length; i++) touches[i].Pointer.Flags = phase;
        if (!InjectTouchInput((uint)touches.Length, touches))
            throw new Win32Exception(Marshal.GetLastWin32Error(), $"Touch phase {phase:x}, {touches.Length} points of {Marshal.SizeOf<Touch>()} B");
    }

    // Coordinates are logical units local to the control. Verify the
    // window under every point, including when another app covers the test.
    public static async Task Trace(Window window, FrameworkElement control, int fingers,
        Func<int, double, (double X, double Y)> local)
    {
        if (!ready)
        {
            if (!InitializeTouchInjection(10, 3)) throw new Win32Exception(Marshal.GetLastWin32Error());
            ready = true;
        }
        nint host = WinRT.Interop.WindowNative.GetWindowHandle(window);
        var area = Microsoft.UI.Windowing.DisplayArea.GetFromWindowId(
            window.AppWindow.Id, Microsoft.UI.Windowing.DisplayAreaFallback.Nearest).WorkArea;
        var dpi = control.XamlRoot.RasterizationScale;
        window.AppWindow.MoveAndResize(new Windows.Graphics.RectInt32(
            area.X + 12, area.Y + 12,
            Math.Min(area.Width - 24, (int)(460 * dpi)), Math.Min(area.Height - 24, (int)(530 * dpi))));
        int pressed = 0, moved = 0, up = 0, cancelled = 0;
        var target = window.Content;
        var press = new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => pressed++);
        var move = new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => moved++);
        var release = new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => up++);
        var cancel = new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => cancelled++);
        target.AddHandler(UIElement.PointerPressedEvent, press, true);
        target.AddHandler(UIElement.PointerMovedEvent, move, true);
        target.AddHandler(UIElement.PointerReleasedEvent, release, true);
        target.AddHandler(UIElement.PointerCanceledEvent, cancel, true);
        Touch[]? active = null;
        try
        {
            window.AppWindow.Show();
            window.Activate();
            await Task.Delay(200);
            for (int step = 0; step <= 16; step++)
            {
                var toRoot = control.TransformToVisual(window.Content);
                var scale = control.XamlRoot.RasterizationScale;
                var contacts = new Touch[fingers];
                for (int finger = 0; finger < fingers; finger++)
                {
                    var (x, y) = local(finger, step / 16.0);
                    if (x < 2 || y < 2 || x >= control.ActualWidth - 2 || y >= control.ActualHeight - 2)
                        throw new InvalidOperationException("Outside the test control");
                    Point p = toRoot.TransformPoint(new Point(x, y));
                    var pt = new Pixel { X = (int)Math.Round(p.X * scale), Y = (int)Math.Round(p.Y * scale) };
                    if (!ClientToScreen(host, ref pt)) throw new Win32Exception(Marshal.GetLastWin32Error());
                    // A WinUI root can be loaded before the window's entrance transition.
                    if (step == 0 && finger == 0)
                    {
                        for (int attempt = 0; attempt < 35 && GetAncestor(WindowFromPoint(pt), 2) != host; attempt++)
                            await Task.Delay(75);
                    }
                    if (GetAncestor(WindowFromPoint(pt), 2) != host)
                        throw new InvalidOperationException($"Test window covered at frame {step}, contact {finger}, pixel {pt.X},{pt.Y}, origin {window.AppWindow.Position.X},{window.AppWindow.Position.Y}, visible {IsWindowVisible(host)}, minimized {IsIconic(host)}, own hit {Owns(WindowFromPoint(pt))}, foreground {Owns(GetForegroundWindow())}");
                    contacts[finger] = new Touch {
                        Pointer = new Pointer { Type = 2, Id = (uint)(finger + 1), Position = pt },
                        Mask = 1,
                        Area = new Box { Left = pt.X - 2, Right = pt.X + 2, Top = pt.Y - 2, Bottom = pt.Y + 2 }
                    };
                }
                Submit(contacts, step == 0 ? Down : Move);
                active = contacts;
                await Task.Delay(23);
            }
            Submit(active!, Up);
            active = null;
        }
        finally
        {
            target.RemoveHandler(UIElement.PointerPressedEvent, press);
            target.RemoveHandler(UIElement.PointerMovedEvent, move);
            target.RemoveHandler(UIElement.PointerReleasedEvent, release);
            target.RemoveHandler(UIElement.PointerCanceledEvent, cancel);
            Console.WriteLine($"XAML touch events {pressed} down {moved} moves {up} up {cancelled} cancelled");
            if (active != null) Submit(active, Cancel);
        }
        await Task.Delay(70);
    }
}
