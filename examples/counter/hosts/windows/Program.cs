using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using RustNativeKit;

namespace Counter;

public sealed partial class CounterApp : Application
{
    private Window? window;
    private WinUIViews? views;
    private ulong key;

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Receive(IntPtr data, nuint length);

    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_fields(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_grid(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_levels(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_notes(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_shares(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_dialogs(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_tints(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_regions(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_focus(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_profile(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_covers(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_swatches(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_spacing(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_reading(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_press(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern void counter_adjust(ulong key, ulong id, ushort value, Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern void counter_interaction(ulong key, ulong id, byte code, Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_scroll(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern void counter_scrolled(ulong key, ulong id, uint offset, uint max, Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_layers(Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern byte counter_edit(ulong key, ulong id,
        [MarshalAs(UnmanagedType.LPWStr)] string? value, nuint length, Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern byte counter_press(ulong key, ulong id, Receive receive);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern void counter_close(ulong key);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern ulong counter_open_native(IntPtr root, int screen);
    [DllImport("counter_native", CallingConvention = CallingConvention.Cdecl)]
    private static extern void counter_close_native(ulong key);

    public CounterApp()
    {
        InitializeComponent();
    }

    // Without an option, C# creates the controls from the commands of Rust.
    // --rust: Rust creates them itself, below a panel of this window.
    // --switches: the screen with a switch of WinUI, which only Rust can create.
    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        UnhandledException += (_, error) => Console.Error.WriteLine(error.Exception.ToString());
        try { LaunchCounter(); }
        catch (Exception error)
        {
            Console.Error.WriteLine(error);
            Environment.ExitCode = 1;
            Exit();
        }
    }

    private void LaunchCounter()
    {
        var options = Environment.GetCommandLineArgs();
        if (options.Contains("--trial"))
        {
            LaunchTrial(options.Contains("--rust"), options.Contains("--history"));
            return;
        }
        var grid = options.Contains("--grid");
        var gallery = options.Contains("--gallery");
        var levels = options.Contains("--levels");
        var notes = options.Contains("--notes");
        var shares = options.Contains("--shares");
        var dialogs = options.Contains("--dialogs");
        var ink = options.Contains("--ink");
        var orbit = options.Contains("--orbit");
        var chapters = options.Contains("--chapters");
        var tints = options.Contains("--tints");
        var adaptive = options.Contains("--adaptive");
        var regions = options.Contains("--regions");
        var motion = options.Contains("--motion");
        var dock = options.Contains("--dock");
        var reveal = options.Contains("--reveal");
        var focus = options.Contains("--focus");
        var profile = options.Contains("--profile");
        var covers = options.Contains("--covers");
        var swatches = options.Contains("--swatches");
        var spacing = options.Contains("--spacing");
        var work = options.Contains("--work");
        var reading = options.Contains("--reading");
        var lookup = options.Contains("--lookup");
        var inbox = options.Contains("--inbox");
        var pressing = options.Contains("--press");
        var scroll = options.Contains("--scroll");
        var layers = options.Contains("--layers");
        var switches = options.Contains("--switches");
        var fields = options.Contains("--fields");
        var history = options.Contains("--history");
        var cards = options.Contains("--cards");
        var photos = options.Contains("--photos");
        if (history || cards || photos || gallery || inbox) RnkitList.Install(NativeLibrary.Load(Path.Combine(AppContext.BaseDirectory, "counter_native.dll")));
        window = new Window { Title = RnkitApp.DisplayName };
        if (RnkitApp.HasIcon) window.AppWindow.SetIcon(Path.Combine(AppContext.BaseDirectory, "rnkit.ico"));
        if (photos || inbox) RnkitImage.Install(NativeLibrary.Load(Path.Combine(AppContext.BaseDirectory, "counter_native.dll")), window);
        var root = inbox ? OpenNative(33)
            : lookup ? OpenNative(32)
            : reading ? (options.Contains("--rust") ? OpenNative(31) : OpenCommands(counter_open_reading))
            : work ? OpenNative(30)
            : spacing ? (options.Contains("--rust") ? OpenNative(29) : OpenCommands(counter_open_spacing))
            : swatches ? (options.Contains("--rust") ? OpenNative(28) : OpenCommands(counter_open_swatches))
            : covers ? (options.Contains("--rust") ? OpenNative(27) : OpenCommands(counter_open_covers))
            : profile ? (options.Contains("--rust") ? OpenNative(26) : OpenCommands(counter_open_profile))
            : focus ? (options.Contains("--rust") ? OpenNative(25) : OpenCommands(counter_open_focus))
            : reveal ? OpenNative(24)
            : dock ? OpenNative(23)
            : motion ? OpenNative(22)
            : regions ? (options.Contains("--rust") ? OpenNative(21) : OpenCommands(counter_open_regions))
            : adaptive ? OpenNative(20)
            : tints ? (options.Contains("--rust") ? OpenNative(19) : OpenCommands(counter_open_tints))
            : chapters ? OpenNative(18)
            : orbit ? OpenNative(17)
            : ink ? OpenNative(16)
            : dialogs ? (options.Contains("--rust") ? OpenNative(15) : OpenCommands(counter_open_dialogs))
            : shares ? (options.Contains("--rust") ? OpenNative(14) : OpenCommands(counter_open_shares))
            : notes ? (options.Contains("--rust") ? OpenNative(13) : OpenCommands(counter_open_notes))
            : levels ? (options.Contains("--rust") ? OpenNative(12) : OpenCommands(counter_open_levels))
            : gallery ? OpenNative(11)
            : grid ? (options.Contains("--rust") ? OpenNative(10) : OpenCommands(counter_open_grid))
            : pressing ? (options.Contains("--rust") ? OpenNative(9) : OpenCommands(counter_open_press))
            : scroll ? (options.Contains("--rust") ? OpenNative(8) : OpenCommands(counter_open_scroll))
            : layers ? (options.Contains("--rust") ? OpenNative(7) : OpenCommands(counter_open_layers))
            : photos ? OpenNative(5) : cards ? OpenNative(4) : history ? OpenNative(3)
            : switches || options.Contains("--rust") ? OpenNative(fields ? 2 : switches ? 1 : 0)
            : OpenCommands(fields ? counter_open_fields : counter_open);
        window.Content = root;
        window.Activate();
        if (options.Contains("--check"))
        {
            window.DispatcherQueue.TryEnqueue(async () => {
                try
                {
                    if (shares)
                    {
                        await Check.Shares(root);
                        Console.WriteLine("WinUI Shares passed");
                    }
                    else if (dialogs)
                    {
                        await Check.Dialogs(root);
                        Console.WriteLine("WinUI Dialogs passed");
                    }
                    else if (ink)
                    {
                        await Check.Ink(root, options.Contains("--touch") ? window : null);
                        Console.WriteLine("WinUI Ink passed");
                    }
                    else if (orbit)
                    {
                        await Check.Orbit(root, options.Contains("--touch") ? window : null);
                        Console.WriteLine("WinUI Orbit passed");
                    }
                    else if (chapters)
                    {
                        await Check.Chapters(root);
                        Console.WriteLine("WinUI Chapters passed");
                    }
                    else if (tints)
                    {
                        await Check.Tints(root);
                        Console.WriteLine("WinUI Tints passed");
                    }
                    else if (adaptive)
                    {
                        await Check.Adaptive(root);
                        Console.WriteLine("WinUI Adaptive passed");
                    }
                    else if (regions)
                    {
                        await Check.Regions(root);
                        Console.WriteLine("WinUI Regions passed");
                    }
                    else if (motion)
                    {
                        await Check.Motion(root);
                        Console.WriteLine("WinUI Motion passed");
                    }
                    else if (dock)
                    {
                        await Check.Dock(root);
                        Console.WriteLine("WinUI Dock passed");
                    }
                    else if (reveal)
                    {
                        await Check.Reveal(root);
                        Console.WriteLine("WinUI Reveal passed");
                    }
                    else if (focus)
                    {
                        await Check.Focus(root);
                        Console.WriteLine("WinUI Focus passed");
                    }
                    else if (profile)
                    {
                        await Check.Profile(root);
                        Console.WriteLine("WinUI Profile passed");
                    }
                    else if (covers)
                    {
                        await Check.Covers(root);
                        Console.WriteLine("WinUI Covers passed");
                    }
                    else if (swatches)
                    {
                        await Check.Swatches(root);
                        Console.WriteLine("WinUI Swatches passed");
                    }
                    else if (spacing)
                    {
                        await Check.Spacing(root);
                        Console.WriteLine("WinUI Spacing passed");
                    }
                    else if (work)
                    {
                        await Check.Work(root);
                        Console.WriteLine("WinUI Work passed");
                    }
                    else if (reading)
                    {
                        await Check.Reading(root);
                        Console.WriteLine("WinUI Reading passed");
                    }
                    else if (inbox)
                    {
                        await Check.Inbox(root);
                        Console.WriteLine("WinUI inbox passed");
                    }
                    else if (lookup)
                    {
                        await Check.Lookup(root);
                        Console.WriteLine("WinUI Lookup passed");
                    }
                    else if (notes)
                    {
                        await Check.Notes(root);
                        Console.WriteLine("WinUI notes passed");
                    }
                    else if (levels)
                    {
                        await Check.Levels(root);
                        Console.WriteLine("WinUI levels passed");
                    }
                    else if (grid || gallery)
                    {
                        await Check.Tiles(root, gallery);
                        Console.WriteLine("WinUI tiles passed");
                    }
                    else if (pressing)
                    {
                        await Check.Pressing(root);
                        Console.WriteLine("WinUI pressing passed");
                    }
                    else if (scroll)
                    {
                        await Check.Scroll(root);
                        Console.WriteLine("WinUI scrolling passed");
                    }
                    else if (layers)
                    {
                        await Check.Layers(root);
                        Console.WriteLine("WinUI layers passed");
                    }
                    else if (photos)
                    {
                        await Check.Photos(root);
                        Console.WriteLine("WinUI photos passed");
                    }
                    else if (cards)
                    {
                        await Check.Cards(root);
                        Console.WriteLine("WinUI cards passed");
                    }
                    else if (history)
                    {
                        await Check.History(root);
                        Console.WriteLine("WinUI history passed");
                    }
                    else if (fields)
                    {
                        await Check.Fields(root);
                        Console.WriteLine("WinUI text input passed");
                    }
                    else if (switches)
                    {
                        await Check.Switches(root);
                        Console.WriteLine("Switch of WinUI passed");
                    }
                    else
                    {
                        await Check.Run(root);
                        Console.WriteLine("Counter UI and keyboard focus passed");
                    }
                }
                catch (Exception error)
                {
                    Console.Error.WriteLine(error);
                    Environment.ExitCode = 1;
                }
                finally { window.Close(); }
            });
        }
    }

    private Grid OpenCommands(Func<Receive, ulong> open)
    {
        var views = new WinUIViews(Press, Edit, Scrolled, Interaction, Adjust);
        this.views = views;
        byte[] initial = [];
        Receive receive = (ptr, len) => initial = Copy(ptr, len);
        key = open(receive);
        views.Apply(initial);
        window!.Closed += (_, _) => {
            var old = key;
            key = 0;
            views.Dispose();
            counter_close(old);
        };
        return views.Root;
    }

    private Grid OpenNative(int screen)
    {
        var root = new Grid();
        // Rust borrows the panel during the call and keeps a reference of its own.
        var pointer = WinRT.MarshalInspectable<object>.FromManaged(root);
        try
        {
            key = counter_open_native(pointer, screen);
        }
        finally
        {
            Marshal.Release(pointer);
        }
        if (key == 0) throw new InvalidOperationException("Rust did not create the controls");
        window!.Closed += (_, _) => {
            var old = key;
            key = 0;
            counter_close_native(old);
        };
        return root;
    }

    private static byte[] Copy(IntPtr ptr, nuint size)
    {
        var data = new byte[checked((int)size)];
        Marshal.Copy(ptr, data, 0, data.Length);
        return data;
    }

    private void Edit(ulong id, string? value)
    {
        byte[] changes = [];
        if (key != 0 && counter_edit(key, id, value, (nuint)(value?.Length ?? 0),
                (ptr, len) => changes = Copy(ptr, len)) != 0)
            views!.Apply(changes);
    }

    private void Adjust(ulong id, ushort value)
    {
        if (key == 0) return;
        byte[] changes = [];
        counter_adjust(key, id, value, (ptr, len) => changes = Copy(ptr,len));
        if (changes.Length > 0) views!.Apply(changes);
    }

    private void Interaction(ulong id, byte code)
    {
        if (key == 0) return;
        byte[] changes = [];
        counter_interaction(key, id, code, (ptr, len) => changes = Copy(ptr,len));
        if (changes.Length > 0) views!.Apply(changes);
    }

    private void Scrolled(ulong id, uint offset, uint maximum)
    {
        if (key == 0) return;
        byte[] changes = [];
        counter_scrolled(key,id,offset,maximum,(ptr, len) => changes = Copy(ptr,len));
        if (changes.Length > 0) views!.Apply(changes);
    }
    private void Press(ulong id)
    {
        byte[] changes = [];
        if (key != 0 && counter_press(key, id, (ptr, len) => changes = Copy(ptr, len)) != 0)
            views!.Apply(changes);
    }
}
