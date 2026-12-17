using System.IO;
using System.Runtime.InteropServices;
using Windows.Graphics.Capture;
using Windows.Graphics.DirectX;
using Windows.Graphics.DirectX.Direct3D11;
using Windows.Graphics.Imaging;
using Windows.Storage.Streams;
using WinRT;

// Capture just the HWND identified by the driver, even if another
// application overlaps it. No screen copy or display fallback.
internal static class Snapshot
{
    [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown),
     Guid("3628E81B-3CAC-4C60-B7F4-23CE0E0C3356")]
    private interface IGraphicsCaptureItemInterop
    {
        IntPtr CreateForWindow(IntPtr window, in Guid iid);
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct FrameBounds { public int Left, Top, Right, Bottom; }

    [DllImport("dwmapi.dll")]
    private static extern int DwmGetWindowAttribute(IntPtr hwnd, int key, out FrameBounds bounds, int size);

    [DllImport("d3d11.dll")]
    private static extern int D3D11CreateDevice(IntPtr adapter, uint type, IntPtr software, uint flags,
        IntPtr levels, uint count, uint version, out IntPtr device, IntPtr level, IntPtr context);

    [DllImport("d3d11.dll")]
    private static extern int CreateDirect3D11DeviceFromDXGIDevice(IntPtr source, out IntPtr device);

    private static IDirect3DDevice Device()
    {
        // D3D_DRIVER_TYPE_HARDWARE, BGRA_SUPPORT, D3D11_SDK_VERSION.
        Marshal.ThrowExceptionForHR(D3D11CreateDevice(0, 1, 0, 0x20, 0, 0, 7, out var d3d, 0, 0));
        IntPtr dxgi = 0, winrt = 0;
        try
        {
            Guid iid = new("54EC77FA-1377-44E6-8C32-88FD5F44C84C");
            Marshal.ThrowExceptionForHR(Marshal.QueryInterface(d3d, ref iid, out dxgi));
            Marshal.ThrowExceptionForHR(CreateDirect3D11DeviceFromDXGIDevice(dxgi, out winrt));
            return MarshalInterface<IDirect3DDevice>.FromAbi(winrt);
        }
        finally
        {
            if (winrt != 0) Marshal.Release(winrt);
            if (dxgi != 0) Marshal.Release(dxgi);
            Marshal.Release(d3d);
        }
    }

    private static GraphicsCaptureItem Item(IntPtr window)
    {
        var factory = GraphicsCaptureItem.As<IGraphicsCaptureItemInterop>();
        var iid = new Guid("79C3F95B-31F7-4EC2-A464-632EF5D30760");
        IntPtr value = factory.CreateForWindow(window, iid);
        try { return GraphicsCaptureItem.FromAbi(value); }
        finally { Marshal.Release(value); }
    }

    public static async Task<string?> Save(IntPtr hwnd, System.Windows.Rect? crop, string output)
    {
        if (!GraphicsCaptureSession.IsSupported()) return "UNSUPPORTED";
        var item = Item(hwnd);
        var size = item.Size;
        if (size.Width <= 0 || size.Height <= 0 || size.Width > 8192 || size.Height > 8192 ||
            size.Width * size.Height > 16 * 1024 * 1024) return "UNSUPPORTED";
        using var device = Device();
        using var pool = Direct3D11CaptureFramePool.CreateFreeThreaded(device,
            DirectXPixelFormat.B8G8R8A8UIntNormalized, 1, size);
        using var session = pool.CreateCaptureSession(item);
        session.IsCursorCaptureEnabled = false;
        var arrived = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        pool.FrameArrived += (_, _) => arrived.TrySetResult();
        session.StartCapture();
        await arrived.Task.WaitAsync(TimeSpan.FromSeconds(5));
        using var frame = pool.TryGetNextFrame();
        if (frame == null || frame.ContentSize.Width != size.Width ||
            frame.ContentSize.Height != size.Height) return "ENVIRONMENT";
        using var image = await SoftwareBitmap.CreateCopyFromSurfaceAsync(frame.Surface,
            BitmapAlphaMode.Premultiplied);
        using var stream = new InMemoryRandomAccessStream();
        var encoder = await BitmapEncoder.CreateAsync(BitmapEncoder.PngEncoderId, stream);
        encoder.SetSoftwareBitmap(image);
        if (crop is System.Windows.Rect rect)
        {
            // Both UIA and DWMWA_EXTENDED_FRAME_BOUNDS report physical pixels.
            Marshal.ThrowExceptionForHR(DwmGetWindowAttribute(hwnd, 9, out var box, Marshal.SizeOf<FrameBounds>()));
            if (box.Right - box.Left != size.Width || box.Bottom - box.Top != size.Height ||
                rect.IsEmpty || rect.Left < box.Left || rect.Top < box.Top ||
                rect.Right > box.Right || rect.Bottom > box.Bottom) return "UNSUPPORTED";
            encoder.BitmapTransform.Bounds = new BitmapBounds {
                X = (uint)(rect.Left - box.Left), Y = (uint)(rect.Top - box.Top),
                Width = (uint)(Math.Ceiling(rect.Right) - Math.Floor(rect.Left)),
                Height = (uint)(Math.Ceiling(rect.Bottom) - Math.Floor(rect.Top))
            };
        }
        await encoder.FlushAsync();
        stream.Seek(0);
        using var file = new FileStream(output, FileMode.CreateNew, FileAccess.Write);
        await stream.AsStreamForRead().CopyToAsync(file);
        return null;
    }
}
