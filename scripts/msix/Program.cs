// Rehearse a real app build without installing the package or changing trust settings.
using System.Diagnostics;
using System.IO.Compression;
using System.Reflection.PortableExecutable;
using System.Text;
using System.Text.Json;
using System.Xml.Linq;

if (args.Length is < 2 or > 3 || (args.Length == 3 && args[2] != "--registry"))
    throw new ArgumentException("Expected <path to rnkit.exe> <new directory> [--registry]");
string cli = Path.GetFullPath(args[0]), root = Path.GetFullPath(args[1]);
if (Path.Exists(root)) throw new IOException("Choose a new directory");

string Run(string program, params string[] options)
{
    var start = new ProcessStartInfo(program) {
        WorkingDirectory = Directory.Exists(root) ? root : Environment.CurrentDirectory,
        UseShellExecute = false,
        RedirectStandardOutput = true,
        StandardOutputEncoding = Encoding.UTF8
    };
    foreach (var option in options) start.ArgumentList.Add(option);
    using var process = Process.Start(start)!;
    string output = process.StandardOutput.ReadToEnd();
    process.WaitForExit();
    if (process.ExitCode != 0) throw new Exception($"{program} {options[0]} failed ({process.ExitCode}) {output}");
    return output;
}

Run(cli, ["init", root, "--name", "reader", "--targets", "windows", ..args.Skip(2)]);
// An app with a build number takes its package version from Cargo.toml.
var manifest = Path.Combine(root, "Cargo.toml");
File.WriteAllText(manifest, File.ReadAllText(manifest).Replace("name = \"reader\"\nversion = \"0.1.0\"", "name = \"reader\"\nversion = \"1.3.5\""));
Run("cargo", "generate-lockfile");

var template = Path.Combine(root, "hosts/windows/Package.template.xml");
string owned = File.ReadAllText(template).Replace("</Package>", "<!-- mine --></Package>");
File.WriteAllText(template, owned);
string original = File.ReadAllText(manifest);
const string title = "R&D 애랑";
File.WriteAllText(manifest, original.Replace("display_name = \"reader\"",
    $"display_name = '{title}'\nschemes = ['rnkit-reader','rnkit-book']\nicon = 'reader.png'"));
using (var icon = new Bitmap(64, 64)) {
    using (var graphics = Graphics.FromImage(icon)) graphics.Clear(Color.SeaGreen);
    icon.Save(Path.Combine(root, "reader.png"), System.Drawing.Imaging.ImageFormat.Png);
}
CheckPackage(title, ["rnkit-reader", "rnkit-book"], true);
File.WriteAllText(manifest, original);
CheckPackage("reader", [], false);
CheckPortable();
Require(File.ReadAllText(template) == owned, "Host template overwritten");
Run(cli, "build", "--target", "windows", "--release", "--locked");
Require(File.Exists(Path.Combine(root, "target/rnkit/windows/release/app/App.exe")), "Unpackaged rebuild failed");
Console.WriteLine("Unpackaged build after MSIX and portable ZIP passed");

static void Require(bool ok, string message)
{
    if (!ok) throw new InvalidDataException(message);
}

void CheckPortable()
{
    string json = Run(cli, "build", "--target", "windows", "--release", "--locked", "--windows-portable", "--json");
    using var report = JsonDocument.Parse(json);
    var artifact = report.RootElement.GetProperty("artifact");
    string path = artifact.GetProperty("path").GetString()!;
    Require(path == "target/rnkit/windows-portable/release/App.zip", json);
    var file = new FileInfo(Path.Combine(root, path));
    using var zip = ZipFile.OpenRead(file.FullName);
    var entries = zip.Entries.ToDictionary(e => e.FullName.Replace('\\', '/'), StringComparer.OrdinalIgnoreCase);
    foreach (var name in new[] { "App.exe", "App.dll", "App.deps.json", "App.runtimeconfig.json",
        "rnkit_host_windows.dll", "Microsoft.ui.xaml.dll", "Microsoft.WindowsAppRuntime.dll",
        "hostfxr.dll", "hostpolicy.dll", "coreclr.dll", "System.Private.CoreLib.dll" })
        Require(entries[name].Length > 0, $"Missing {name}");
    foreach (var name in entries.Keys)
    {
        Require(!Path.IsPathRooted(name) && !name.Split('/').Contains(".."), $"Invalid ZIP path {name}");
        Require(Path.GetExtension(name).ToLowerInvariant() is not (".pfx" or ".pdb" or ".rs" or ".cs" or ".csproj" or ".msix" or ".zip"),
            $"Unexpected {name}");
    }
    using var config = entries["App.runtimeconfig.json"].Open();
    using var runtime = JsonDocument.Parse(config);
    var options = runtime.RootElement.GetProperty("runtimeOptions");
    Require(!options.TryGetProperty("framework", out _) && !options.TryGetProperty("frameworks", out _),
        "Portable app requires an external .NET runtime");
    Require(options.GetProperty("includedFrameworks").EnumerateArray()
        .Any(x => x.GetProperty("name").GetString() == "Microsoft.NETCore.App"), "Runtime not included");
    CheckImports(entries["rnkit_host_windows.dll"]);
    Console.WriteLine($"Portable ZIP checked {entries.Count} entries, {file.Length} bytes");
}

void CheckPackage(string title, string[] schemes, bool custom)
{
    string json = Run(cli, "build", "--target", "windows", "--release", "--locked", "--windows-msix", "--json");
    using var report = JsonDocument.Parse(json);
    var artifact = report.RootElement.GetProperty("artifact");
    string path = artifact.GetProperty("path").GetString()!;
    Require(report.RootElement.GetProperty("ok").GetBoolean() &&
        path == "target/rnkit/windows-msix/release/App.msix" &&
        artifact.GetProperty("description").GetString()!.Contains("unsigned"), json);
    var file = new FileInfo(Path.Combine(root, path));
    using var zip = ZipFile.OpenRead(file.FullName);
    var entries = zip.Entries.ToDictionary(e => e.FullName.Replace('\\', '/'), StringComparer.OrdinalIgnoreCase);
    foreach (var name in new[] { "App.exe", "App.dll", "rnkit_host_windows.dll", "Microsoft.ui.xaml.dll",
        "Microsoft.WindowsAppRuntime.dll", "coreclr.dll", "System.Private.CoreLib.dll",
        "AppxManifest.xml", "AppxBlockMap.xml" })
        Require(entries[name].Length > 0, $"Missing {name}");
    foreach (var name in new[] { "AppxSignature.p7x", "onnxruntime.dll", "DirectML.dll" })
        Require(!entries.ContainsKey(name), $"Unexpected {name}");
    foreach (var name in entries.Keys)
        Require(Path.GetExtension(name).ToLowerInvariant() is not (".pfx" or ".pdb" or ".rs" or ".cs" or ".csproj" or ".msix"), $"Unexpected {name}");

    XNamespace ns = "http://schemas.microsoft.com/appx/manifest/foundation/windows10";
    XNamespace uap = "http://schemas.microsoft.com/appx/manifest/uap/windows10";
    using var stream = entries["AppxManifest.xml"].Open();
    var doc = XElement.Load(stream);
    var identity = doc.Element(ns + "Identity")!;
    var props = doc.Element(ns + "Properties")!;
    var app = doc.Descendants(ns + "Application").Single();
    var view = app.Element(uap + "VisualElements")!;
    Require((string?)identity.Attribute("Name") == "RNKit.reader" &&
        (string?)identity.Attribute("Version") == "1.3.5.0" &&
        (string?)identity.Attribute("ProcessorArchitecture") == "x64" &&
        (string?)app.Attribute("Executable") == "App.exe", "Wrong identity");
    Require((string?)view.Attribute("DisplayName") == title &&
        (string?)props.Element(ns + "DisplayName") == title, "Wrong title");
    var actual = app.Descendants(uap + "Protocol").Select(n => (string?)n.Attribute("Name"));
    Require(actual.SequenceEqual(schemes), "Wrong or stale protocols");
    void Logo(string? value, string label, int size) {
        string name = $"RnkitAssets/{label}.png";
        Require(value?.Replace('\\','/') == name, $"Wrong path for {name}");
        using var input = entries[name].Open();
        using var image = new Bitmap(input);
        Require(image.Width == size && image.Height == size, $"Wrong dimensions for {name}");
        Require((image.GetPixel(3,3).ToArgb() == Color.SeaGreen.ToArgb()) == custom, $"Stale {name}");
    }
    Logo((string?)props.Element(ns + "Logo"), "StoreLogo", 50);
    Logo((string?)view.Attribute("Square44x44Logo"), "Square44x44Logo", 44);
    Logo((string?)view.Attribute("Square150x150Logo"), "Square150x150Logo", 150);
    Require(entries["rnkit.ico"].Length > 0, "Missing ICO");
    CheckImports(entries["rnkit_host_windows.dll"]);
    Console.WriteLine($"Checked {entries.Count} files, {file.Length} bytes, {schemes.Length} protocols");
}

// A development machine can mask an accidental dependency on the host's VC runtime.
static void CheckImports(ZipArchiveEntry dll)
{
    using var data = new MemoryStream();
    using (var input = dll.Open()) input.CopyTo(data);
    data.Position = 0;
    using var pe = new PEReader(data);
    var dir = pe.PEHeaders.PEHeader!.ImportTableDirectory;
    Require(dir.Size >= 20, "Missing import directory");
    var imports = pe.GetSectionData(dir.RelativeVirtualAddress).GetReader(0, dir.Size);
    while (imports.RemainingBytes >= 20) {
        imports.Offset += 12;
        int name = imports.ReadInt32();
        imports.Offset += 4;
        if (name == 0) return;
        var text = pe.GetSectionData(name).GetReader();
        var end = text.IndexOf(0);
        var dependency = text.ReadUTF8(end);
        Require(!dependency.StartsWith("VCRUNTIME", StringComparison.OrdinalIgnoreCase),
            $"External runtime in Rust host {dependency}");
    }
    throw new InvalidDataException("Invalid import directory");
}
