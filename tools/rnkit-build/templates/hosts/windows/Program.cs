using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using RustNativeKit;
using Microsoft.Windows.AppLifecycle;

namespace Reader;

public sealed partial class ReaderApp : Application
{
    private readonly Dictionary<ulong, Window> windows = new();
    private readonly CreateWindow createWindow;
    private readonly WindowAction windowAction;
    private ulong active;
    private AppInstance? primary;
    private Microsoft.UI.Dispatching.DispatcherQueue? dispatcher;
    private IntPtr module;

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate ulong CreateWindow(ulong ticket, IntPtr title, nuint length, in WindowSizeRequest size);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate byte WindowAction(ulong key, byte operation);

    [DllImport("rnkit_host_windows", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong rnkit_mount_window_with_options(IntPtr root, ulong ticket, CreateWindow create, WindowAction action);
    [DllImport("rnkit_host_windows", CallingConvention = CallingConvention.Cdecl)]
    private static extern void rnkit_close(ulong key);

    public ReaderApp()
    {
        createWindow = CreateChild;
        windowAction = Act;
        InitializeComponent();
    }

    [DllImport("rnkit_host_windows", CallingConvention = CallingConvention.Cdecl)]
    private static extern byte rnkit_open_url(ulong key, [MarshalAs(UnmanagedType.LPUTF8Str)] string uri);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    private static extern IntPtr CommandLineToArgvW(string commandLine, out int count);
    [DllImport("kernel32.dll")]
    private static extern IntPtr LocalFree(IntPtr memory);

    // An unpackaged redirected launch can include the quoted executable path.
    // Parse that launch's argv, never the receiving process's original argv.
    private static string? LaunchLink(string commandLine)
    {
        if (string.IsNullOrWhiteSpace(commandLine)) return null;
        var argv = CommandLineToArgvW(commandLine, out int count);
        if (argv == IntPtr.Zero) return null;
        try
        {
            for (int i = 0; i < count; i++)
            {
                var arg = Marshal.PtrToStringUni(Marshal.ReadIntPtr(argv, i * IntPtr.Size));
                if (Allowed(arg) is { } uri) return uri;
            }
            return null;
        }
        finally { LocalFree(argv); }
    }

    private static string? Link(AppActivationArguments activation) => activation.Data switch
    {
        Windows.ApplicationModel.Activation.IProtocolActivatedEventArgs protocol => Allowed(protocol.Uri.OriginalString),
        Windows.ApplicationModel.Activation.ILaunchActivatedEventArgs launch => LaunchLink(launch.Arguments),
        _ => null
    };

    private static string? Allowed(string? raw)
    {
        if (raw is null || !Uri.TryCreate(raw, UriKind.Absolute, out var uri)) return null;
        return RnkitApp.Schemes.Contains(uri.Scheme, StringComparer.OrdinalIgnoreCase) ? raw : null;
    }

    private ulong CreateChild(ulong ticket, IntPtr title, nuint length, in WindowSizeRequest size)
    {
        try
        {
            var text = title == IntPtr.Zero ? null : Marshal.PtrToStringUTF8(title, checked((int)length));
            return Open(ticket, text ?? RnkitApp.DisplayName, size, null);
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error);
            return 0;
        }
    }

    private byte Act(ulong key, byte operation)
    {
        if (!windows.TryGetValue(key, out var window)) return 0;
        try
        {
            if (operation == 0) window.Activate();
            else if (operation == 1) window.Close();
            else return 0;
            return 1;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error);
            return 0;
        }
    }

    // The Rust entry lends this record only until CreateChild returns.
    [StructLayout(LayoutKind.Sequential)]
    private readonly struct WindowSizeRequest
    {
        public readonly ushort Width, Height, MinWidth, MinHeight, MaxWidth, MaxHeight;
        public readonly byte Resizable;

        public WindowSizeRequest()
        {
            Width = RnkitApp.WindowWidth;
            Height = RnkitApp.WindowHeight;
            MinWidth = RnkitApp.MinWidth;
            MinHeight = RnkitApp.MinHeight;
            MaxWidth = RnkitApp.MaxWidth;
            MaxHeight = RnkitApp.MaxHeight;
            Resizable = RnkitApp.Resizable ? (byte)1 : (byte)0;
        }
    }

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    private static void ConfigureSize(Window window, Grid panel, WindowSizeRequest request)
    {
        bool limits = request.MinWidth != 0 || request.MaxWidth != 0;
        if (!limits && request.Width == 0 && request.Resizable != 0) return;
        var app = window.AppWindow;
        var presenter = app.Presenter as Microsoft.UI.Windowing.OverlappedPresenter
            ?? throw new InvalidOperationException("Expected an overlapped window");
        if (request.Resizable == 0)
        {
            presenter.IsMaximizable = false;
            presenter.IsResizable = false;
        }

        // The XamlRoot can be absent before the first Activate. Query the
        // native window so the initial request already uses the monitor DPI.
        var hwnd = WinRT.Interop.WindowNative.GetWindowHandle(window);
        double scale = GetDpiForWindow(hwnd) / 96.0;
        if (scale <= 0) scale = panel.XamlRoot?.RasterizationScale ?? 1;
        int Pixels(int units) => (int)Math.Round(units * scale, MidpointRounding.AwayFromZero);
        void ApplyLimits()
        {
            // OverlappedPresenter limits cover the full frame. The public
            // API, ResizeClient and Rust environment use the client area.
            var size = app.Size;
            var client = app.ClientSize;
            int border = size.Width - client.Width, chrome = size.Height - client.Height;
            if (request.MinWidth > 0)
            {
                presenter.PreferredMinimumWidth = Pixels(request.MinWidth) + border;
                presenter.PreferredMinimumHeight = Pixels(request.MinHeight) + chrome;
            }
            if (request.MaxWidth > 0)
            {
                presenter.PreferredMaximumWidth = Pixels(request.MaxWidth) + border;
                presenter.PreferredMaximumHeight = Pixels(request.MaxHeight) + chrome;
            }
        }

        if (limits) ApplyLimits();
        if (limits || request.Width != 0)
        {
            var client = app.ClientSize;
            int Dimension(int current, ushort start, ushort min, ushort max) => Math.Clamp(
                start == 0 ? current : Pixels(start), Pixels(min), max == 0 ? int.MaxValue : Pixels(max));
            app.ResizeClient(new Windows.Graphics.SizeInt32(
                Dimension(client.Width, request.Width, request.MinWidth, request.MaxWidth),
                Dimension(client.Height, request.Height, request.MinHeight, request.MaxHeight)));
        }

        if (!limits) return;
        XamlRoot? observed = null;
        void OnScaleChanged(XamlRoot root, XamlRootChangedEventArgs args)
        {
            if (scale == root.RasterizationScale) return;
            scale = root.RasterizationScale;
            ApplyLimits();
        }
        void Observe(object sender, RoutedEventArgs args)
        {
            panel.Loaded -= Observe;
            observed = panel.XamlRoot;
            if (observed == null) return;
            scale = observed.RasterizationScale;
            ApplyLimits();
            observed.Changed += OnScaleChanged;
        }
        panel.Loaded += Observe;
        window.Closed += (_, _) =>
        {
            panel.Loaded -= Observe;
            if (observed != null) observed.Changed -= OnScaleChanged;
        };
    }

    private ulong Open(ulong ticket, string title, WindowSizeRequest size, string? initial)
    {
        var window = new Window { Title = title };
        ulong key = 0;
        IDisposable? extensions = null;
        void Release()
        {
            if (key == 0) return;
            var closed = key;
            key = 0;
            windows.Remove(closed);
            if (active == closed) active = windows.Keys.FirstOrDefault();
            try { rnkit_close(closed); }
            finally { extensions?.Dispose(); }
            if (primary != null && windows.Count == 0)
            {
                primary.Activated -= Receive;
                primary.UnregisterKey();
                primary = null;
            }
        }
        try
        {
            if (RnkitApp.HasIcon) window.AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "rnkit.ico"));
            var panel = new Grid();
            window.Content = panel;
            ConfigureSize(window, panel, size);
            if (ticket == 0) RnkitImage.Install(module, window);
            var pointer = WinRT.MarshalInspectable<object>.FromManaged(panel);
            try { key = rnkit_mount_window_with_options(pointer, ticket, createWindow, windowAction); }
            finally { Marshal.Release(pointer); }
            if (key == 0) throw new InvalidOperationException("Cannot mount the Rust screen");
            windows.Add(key, window);
            window.Closed += (_, _) => Release();
            window.Activated += (_, change) =>
            {
                if (key != 0 && change.WindowActivationState != WindowActivationState.Deactivated)
                    active = key;
            };
#if RNKIT_EXTENSIONS
            extensions = RnkitExtensions.Attach(window);
#endif
            if (initial != null) rnkit_open_url(key, initial);
            if (key != 0) window.Activate();
            return key;
        }
        catch
        {
            Release();
            window.Close();
            throw;
        }
    }

    private void Receive(object? sender, AppActivationArguments activation)
    {
        if (Link(activation) is not { } uri) return;
        dispatcher?.TryEnqueue(() =>
        {
            var key = active != 0 ? active : windows.Keys.FirstOrDefault();
            if (windows.TryGetValue(key, out var target) && rnkit_open_url(key, uri) != 0)
                target.Activate();
        });
    }

    protected override async void OnLaunched(LaunchActivatedEventArgs args)
    {
        string? initial = null;
        if (RnkitApp.Schemes.Length != 0)
        {
            var activation = AppInstance.GetCurrent().GetActivatedEventArgs();
            initial = Link(activation) ?? Environment.GetCommandLineArgs().Skip(1).Select(Allowed).FirstOrDefault(s => s != null);
            var owner = AppInstance.FindOrRegisterForKey("rnkit-links");
            if (owner.IsCurrent)
            {
                dispatcher = Microsoft.UI.Dispatching.DispatcherQueue.GetForCurrentThread();
                primary = owner;
                primary.Activated += Receive;
            }
            else if (initial != null)
            {
                await owner.RedirectActivationToAsync(activation);
                Exit();
                return;
            }
        }
        module = NativeLibrary.Load(Path.Combine(AppContext.BaseDirectory, "rnkit_host_windows.dll"));
        RnkitList.Install(module);
        Open(0, RnkitApp.DisplayName, new WindowSizeRequest(), initial);
    }
}
