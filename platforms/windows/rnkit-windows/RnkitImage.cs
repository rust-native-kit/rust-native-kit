using System.Runtime.InteropServices;
using System.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;
using Windows.Web.Http.Filters;

namespace RustNativeKit;

// The dispatcher owns controls and the decoded bitmap. The Windows HTTP
// stack revalidates its disk cache and WIC performs asynchronous scaling.
internal static class RnkitImage
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate IntPtr Create(ushort w, ushort h, byte cover, IntPtr label, nuint len);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Start(ulong job, IntPtr url, nuint len, uint w, uint h, byte cover);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Cancel(ulong job);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Show(IntPtr view, IntPtr image);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate double Scale();
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Register(Create create, Start start, Cancel cancel, Show show, Scale scale);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Loaded(ulong job, IntPtr image, nuint cost, IntPtr header, nuint len, ulong age);

    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr hwnd);

    // WinINet can omit Cache-Control when returning a fresh cached body.
    // Ask the HTTP cache first in that case, then reuse only an identical
    // body and transform. Weak entries never pin unused decoded images.
    private readonly record struct ContentKey(string Digest, uint Width, uint Height, bool Cover);
    [ThreadStatic] private static Dictionary<ContentKey, WeakReference<SoftwareBitmapSource>>? decoded;
    private static readonly System.Runtime.CompilerServices.ConditionalWeakTable<Image, SoftwareBitmapSource> displayed = new();
    // WinUI can read the pixels again when a cached source re-enters the tree.
    // Do not close the SoftwareBitmap at the end of the decode task. Keep its
    // backing store with the source without extending the source's lifetime.
    private static readonly System.Runtime.CompilerServices.ConditionalWeakTable<SoftwareBitmapSource,SoftwareBitmap> backing = new();
    internal static long Decodes { get; private set; }
    private static Loaded completed = null!;
    private static readonly Windows.Web.Http.HttpClient Client =
        new(new HttpBaseProtocolFilter { CookieUsageBehavior = HttpCookieUsageBehavior.NoCookies });
    [ThreadStatic] private static Dictionary<ulong,CancellationTokenSource>? requests;
    [ThreadStatic] private static IntPtr windowHandle;
    private static readonly Scale Density = () => Math.Max(1, GetDpiForWindow(windowHandle)/96.0);
    private static readonly Create NewView = (w,h,cover,label,len) =>
    {
        try
        {
            var image = new Image { Width=w, Height=h, Stretch=cover==1 ? Stretch.UniformToFill : Stretch.Uniform };
            AutomationProperties.SetName(image,Marshal.PtrToStringUTF8(label,(int)len) ?? "");
            return WinRT.MarshalInspectable<object>.FromManaged(image);
        }
        catch (Exception e) { Console.Error.WriteLine(e); return IntPtr.Zero; }
    };
    private static readonly Show Display = (view,value) =>
    {
        try
        {
            var image = (Image)WinRT.MarshalInspectable<object>.FromAbi(view);
            displayed.Remove(image);
            var source = value==IntPtr.Zero ? null : (SoftwareBitmapSource)WinRT.MarshalInspectable<object>.FromAbi(value);
            if (source != null) displayed.Add(image,source);
            image.Source = source;
        }
        catch(Exception e) { Console.Error.WriteLine(e); }
    };
    private static readonly Cancel Stop = job =>
    {
        if (requests != null && requests.Remove(job,out var owner)) owner.Cancel();
    };
    private static readonly Start Begin = (job,url,len,w,h,cover) =>
        _ = Load(job,Marshal.PtrToStringUTF8(url,(int)len) ?? "",w,h,cover!=0);

    public static void Install(IntPtr module, Window window)
    {
        windowHandle = WinRT.Interop.WindowNative.GetWindowHandle(window);
        completed = Marshal.GetDelegateForFunctionPointer<Loaded>(NativeLibrary.GetExport(module,"rnkit_win_image_loaded"));
        Marshal.GetDelegateForFunctionPointer<Register>(NativeLibrary.GetExport(module,"rnkit_win_image_install"))
            (NewView,Begin,Stop,Display,Density);
    }
    private static unsafe void Deliver(ulong job, SoftwareBitmapSource value, nuint cost, string policy, ulong age)
    {
        var data = Encoding.UTF8.GetBytes(policy);
        fixed (byte* header = data)
            completed(job,WinRT.MarshalInspectable<object>.FromManaged(value),cost,(IntPtr)header,(nuint)data.Length,age);
    }
    private static async Task<IInputStream> OpenResource(string name, CancellationToken ct)
    {
        // The same relative resource directory travels with the unpackaged,
        // portable and MSIX hosts. WIC handles both local and network images.
        var path = Path.Combine(AppContext.BaseDirectory, name);
        var file = await Windows.Storage.StorageFile.GetFileFromPathAsync(Path.GetFullPath(path)).AsTask(ct);
        return await file.OpenSequentialReadAsync().AsTask(ct);
    }

    private static async Task Load(ulong job, string url, uint width, uint height, bool cover)
    {
        using var owner = new CancellationTokenSource(TimeSpan.FromSeconds(20));
        var active = requests ??= new();
        active[job]=owner;
        var ct=owner.Token;
        try
        {
            var local=url.StartsWith("rnkit-images/", StringComparison.Ordinal);
            using var response=local ? null :
                await Client.GetAsync(new Uri(url),Windows.Web.Http.HttpCompletionOption.ResponseHeadersRead).AsTask(ct);
            response?.EnsureSuccessStatusCode();
            const uint limit = 16 * 1024 * 1024;
            if (response?.Content.Headers.ContentLength > limit) throw new InvalidDataException();
            var policy=response==null ? "" : response.Headers.TryGetValue("Cache-Control",out var header)
                ? header : response.Headers.CacheControl.ToString();
            var hash=response!=null && string.IsNullOrWhiteSpace(policy) && response.Source==Windows.Web.Http.HttpResponseMessageSource.Cache
                ? Windows.Security.Cryptography.Core.HashAlgorithmProvider.OpenAlgorithm("SHA256").CreateHash() : null;
            using var input=response==null ? await OpenResource(url,ct) :
                await response.Content.ReadAsInputStreamAsync().AsTask(ct);
            using var buffer=new InMemoryRandomAccessStream();
            var block=new Windows.Storage.Streams.Buffer(65536);
            for (;;)
            {
                var chunk=await input.ReadAsync(block,block.Capacity,InputStreamOptions.Partial).AsTask(ct);
                if (chunk.Length==0) break;
                if (buffer.Size+chunk.Length > limit) throw new InvalidDataException();
                hash?.Append(chunk);
                await buffer.WriteAsync(chunk).AsTask(ct);
            }
            var reuse=decoded ??= new();
            ContentKey? key=null;
            if (hash!=null)
            {
                var digest=Windows.Security.Cryptography.CryptographicBuffer.EncodeToHexString(hash.GetValueAndReset());
                key=new ContentKey(digest,width,height,cover);
                if (reuse.TryGetValue(key.Value,out var weak) && weak.TryGetTarget(out var existing))
                {
                    if (active.Remove(job)) Deliver(job,existing,0,"",0);
                    return;
                }
            }
            Decodes++;
            buffer.Seek(0);
            var decoder=await BitmapDecoder.CreateAsync(buffer).AsTask(ct);
            if ((ulong)decoder.PixelWidth*decoder.PixelHeight>100_000_000) throw new InvalidDataException();
            double sx=(double)width/decoder.OrientedPixelWidth, sy=(double)height/decoder.OrientedPixelHeight;
            double ratio=Math.Min(1,Math.Min(cover ? Math.Max(sx,sy) : Math.Min(sx,sy),
                4096.0/Math.Max(decoder.PixelWidth,decoder.PixelHeight)));
            var transform=new BitmapTransform {
                // Average the covered source pixels when shrinking high-DPI artwork.
                InterpolationMode=BitmapInterpolationMode.Fant,
                ScaledWidth=Math.Max(1,(uint)Math.Ceiling(decoder.PixelWidth*ratio)),
                ScaledHeight=Math.Max(1,(uint)Math.Ceiling(decoder.PixelHeight*ratio))
            };
            var bitmap=await decoder.GetSoftwareBitmapAsync(BitmapPixelFormat.Bgra8,BitmapAlphaMode.Premultiplied,
                transform,ExifOrientationMode.RespectExifOrientation,ColorManagementMode.ColorManageToSRgb).AsTask(ct);
            var source=new SoftwareBitmapSource();
            await source.SetBitmapAsync(bitmap).AsTask(ct);
            ct.ThrowIfCancellationRequested();
            var age=(ulong)Math.Max(0,response?.Headers.Age?.TotalSeconds ?? 0);
            if (key.HasValue)
            {
                if (reuse.Count>=256) reuse.Remove(reuse.Keys.First());
                reuse[key.Value]=new WeakReference<SoftwareBitmapSource>(source);
            }
            if (active.Remove(job)) Deliver(job,source,(nuint)(bitmap.PixelWidth*bitmap.PixelHeight*4),policy,age);
        }
        catch(Exception e)
        {
            if (!active.Remove(job)) return;
            Console.Error.WriteLine($"Thumbnail failed ({e.GetType().Name}, {e.HResult:X})");
            completed(job,IntPtr.Zero,0,IntPtr.Zero,0,0);
        }
    }
}
