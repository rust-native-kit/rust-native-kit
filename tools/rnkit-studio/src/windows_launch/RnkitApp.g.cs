namespace Reader;

// Session 0 allows offscreen DX12 rendering but cannot create a composition
// swap chain. Stop before generated XAML startup or any project operation.
internal static class StudioDesktop
{
    [System.Runtime.CompilerServices.ModuleInitializer]
    internal static void RequireDesktop()
    {
        if (!Environment.UserInteractive) Environment.Exit(77);
    }
}

// Identical window options to the Studio AppKit host, in logical points.
internal static partial class RnkitApp
{
    // The optional partial method is compiled out of the normal host.
    static RnkitApp() => StartWindowCheck();
    static partial void StartWindowCheck();
    internal const string DisplayName = "RNKit Studio";
    internal static readonly string[] Schemes = [];
    internal static readonly bool HasIcon = true;
    // The first window, without a project, is smaller than the editor.
    private static readonly bool Start = Environment.GetCommandLineArgs() is { Length: 1 } || Environment.GetCommandLineArgs().Contains("--start");
    internal static readonly ushort WindowWidth = Start ? (ushort)960 : (ushort)1420;
    internal static readonly ushort WindowHeight = Start ? (ushort)620 : (ushort)864;
    internal const ushort MinWidth = 880, MinHeight = 620;
    internal const ushort MaxWidth = 0, MaxHeight = 0;
    internal const bool Resizable = true;
}
