using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.Json;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.Graphics.Imaging;
using RustNativeKit;

namespace Counter;

public sealed partial class CounterApp
{
    private void LaunchTrial(bool kit, bool history)
    {
        UnhandledException += (_,e) => PhotoTrial.Log("WinUI "+e.Exception);
        window = new Window { Title = history ? "History trial" : "Photo trial" };
        var container = new Grid();
        window.Content = container;
        window.Activate();
        window.DispatcherQueue.TryEnqueue(async () =>
        {
            try
            {
                void Open(Grid panel)
                {
                    var lib = NativeLibrary.Load(Path.Combine(AppContext.BaseDirectory, "counter_native.dll"));
                    RnkitList.Install(lib);
                    if (!history) RnkitImage.Install(lib, window);
                    var ptr = WinRT.MarshalInspectable<object>.FromManaged(panel);
                    try { key = counter_open_native(ptr, history ? 3 : 6); }
                    finally { Marshal.Release(ptr); }
                    if (key == 0) throw new InvalidOperationException("Trial did not open");
                }
                void Close() { counter_close_native(key); key = 0; }
                if (history) await new HistoryTrial(container).Run(kit, Open, Close);
                else await new PhotoTrial(container).Run(kit, Open, Close);
            }
            catch (Exception e)
            {
                PhotoTrial.Log(e.ToString());
                Environment.ExitCode = 1;
            }
            finally { window.Close(); }
        });
    }
}

internal sealed class PhotoTrial(Grid root)
{
    internal static void Log(string line)
    {
        if (Environment.GetEnvironmentVariable("RNKIT_TRIAL_LOG") is string path)
            File.AppendAllText(path,line+Environment.NewLine);
        else Console.WriteLine(line);
    }
    private readonly Stopwatch clock = Stopwatch.StartNew();
    private readonly Process process = Process.GetCurrentProcess();
    private double Now => clock.Elapsed.TotalMilliseconds;
    private double Cpu => process.TotalProcessorTime.TotalMilliseconds;
    private double Resident()
    {
        process.Refresh();
        return process.WorkingSet64 / 1048576.0;
    }
    private ItemsRepeater rows = null!;
    private ScrollViewer scroll = null!;
    private NativePhotos? reference;
    private async Task Ready(int first)
    {
        for (int n = 0; n < 400; n++)
        {
            bool Loaded(int i) =>
                ((rows.TryGetElement(i) as Grid)?.Children.FirstOrDefault() as StackPanel)?.Children[0] is Image { Source: not null };
            if (Math.Abs(scroll.VerticalOffset-first*84)<1 && Enumerable.Range(first,4).All(Loaded))
                return;
            await Task.Delay(10);
        }
        throw new TimeoutException($"Photos missing at {first}, y={scroll.VerticalOffset}, extent={scroll.ExtentHeight}");
    }
    private Action? onFrame;
    private void Render(object? sender, object args) => onFrame?.Invoke();
    private async Task<object> Sweep(bool back)
    {
        var times = new List<double>(96);
        var done = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        double last=0, startCpu=0, elapsedCpu=0, peak=Resident();
        void Tick()
        {
            if (done.Task.IsCompleted) return;
            try
            {
                var time=Now;
                if (last!=0)
                {
                    times.Add(time-last);
                    if (times.Count%8==0) peak=Math.Max(peak,Resident());
                }
                else startCpu=Cpu;
                if (times.Count==96)
                {
                    elapsedCpu=Cpu-startCpu;
                    done.TrySetResult(true);
                    return;
                }
                last=time;
                var step=times.Count+1;
                var target=28*(back ? 96-step : step);
                if (!scroll.DispatcherQueue.TryEnqueue(() => {
                    try { scroll.ChangeView(null,target,null,true); }
                    catch (Exception e) { done.TrySetException(e); }
                })) throw new InvalidOperationException("Dispatcher closed");
            }
            catch (Exception e) { done.TrySetException(e); }
        }
        onFrame=Tick;
        try { await done.Task.WaitAsync(TimeSpan.FromSeconds(15)); }
        finally { onFrame=null; }
        await Ready(back ? 0 : 32);
        return new {frames=times, cpuMs=elapsedCpu, peakMiB=peak};
    }
    internal async Task Run(bool kit, Action<Grid> open, Action close)
    {
        await Task.Delay(200);
        var startMiB=Resident();
        var start=Now;
        if (kit)
        {
            open(root);
            var list=(RnkitList)((StackPanel)root.Children.Single()).Children[0];
            rows=list.Rows;
            scroll=list.Scroll;
        }
        else
        {
            reference=new NativePhotos(root);
            rows=reference.Rows;
            scroll=reference.Scroll;
        }
        var mountMs=Now-start;
        await Ready(0);
        var firstMs=Now-start;
        if (scroll.ExtentHeight!=8400000 || scroll.ViewportHeight!=336)
            throw new InvalidOperationException($"Unexpected height {scroll.ExtentHeight}/{scroll.ViewportHeight}");
        var readyMiB=Resident();
        object down,up;
        CompositionTarget.Rendering+=Render;
        try
        {
            down=await Sweep(false);
            await Task.Delay(250);
            up=await Sweep(true);
        }
        finally { CompositionTarget.Rendering-=Render; }
        start=Now;
        if (kit) close();
        else reference!.Dispose();
        root.Children.Clear();
        reference=null;
        rows=null!;
        scroll=null!;
        var closeMs=Now-start;
        await Task.Delay(500);
        var afterMiB=Resident();
        var json=JsonSerializer.Serialize(new {
            engine=kit?"rnkit":"native", startMiB,mountMs,firstMs,readyMiB,down,up,closeMs,afterMiB
        });
        Log("TRIAL "+json);
    }
}

// Fixed-size, recycling ItemsRepeater with WinRT HTTP and WIC scaled decoding.
internal sealed class NativePhotos : IDisposable
{
    internal readonly ItemsRepeater Rows = new() { VerticalCacheLength=0 };
    internal readonly ScrollViewer Scroll = new() {
        Width=300,Height=336,HorizontalScrollMode=ScrollMode.Disabled,
        VerticalScrollBarVisibility=ScrollBarVisibility.Auto
    };
    private readonly Windows.Web.Http.HttpClient client=new();
    private readonly List<SoftwareBitmap> backing=new();
    private readonly string nonce=Guid.NewGuid().ToString("N");
    private readonly Dictionary<int,Task<SoftwareBitmapSource>> pictures=new();
    private readonly TextBlock status=new(){Text="100,000 photos",HorizontalAlignment=HorizontalAlignment.Center};
    private int chosen = -1;

    internal NativePhotos(Grid root)
    {
        Rows.Layout=new StackLayout { Orientation=Orientation.Vertical, Spacing=0 };
        Rows.ItemTemplate=(DataTemplate)XamlReader.Load("""
            <DataTemplate xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation">
              <Grid Height="84" Width="300">
                <StackPanel Orientation="Horizontal" HorizontalAlignment="Center" VerticalAlignment="Center" Spacing="10">
                  <Image Width="84" Height="64" Stretch="UniformToFill"/>
                  <StackPanel VerticalAlignment="Center" Spacing="4" MinWidth="108">
                    <TextBlock TextAlignment="Center" FontSize="17"/>
                    <TextBlock TextAlignment="Center" FontSize="17"/>
                  </StackPanel>
                  <Button MinWidth="64" MinHeight="48" Background="#2F55E6" Foreground="White" CornerRadius="14">Pick</Button>
                </StackPanel>
              </Grid>
            </DataTemplate>
            """);
        Rows.ElementPrepared+=Bind;
        Rows.ElementClearing+=Release;
        Rows.ItemsSource=Enumerable.Range(0,100000).ToArray();
        Scroll.Content=Rows;
        var panel=new StackPanel { Spacing=10,HorizontalAlignment=HorizontalAlignment.Center,VerticalAlignment=VerticalAlignment.Center };
        panel.Children.Add(Scroll);
        var actions=new StackPanel {Orientation=Orientation.Horizontal,Spacing=8,HorizontalAlignment=HorizontalAlignment.Center};
        foreach(var title in new[]{"Swap","Mid","End","Back"})
            actions.Children.Add(new Button {Content=title,MinWidth=48,MinHeight=48});
        panel.Children.Add(actions);
        panel.Children.Add(status);
        root.Children.Add(panel);
    }
    private async Task<SoftwareBitmapSource> Load(int k, double scale)
    {
        using var response=await client.GetAsync(new Uri($"http://127.0.0.1:18637/photo/{k}.png?native={nonce}"));
        response.EnsureSuccessStatusCode();
        var bytes=await response.Content.ReadAsBufferAsync();
        using var stream=new Windows.Storage.Streams.InMemoryRandomAccessStream();
        await stream.WriteAsync(bytes);
        stream.Seek(0);
        var decoder=await BitmapDecoder.CreateAsync(stream);
        var transform=new BitmapTransform {
            ScaledWidth=(uint)Math.Ceiling(96*scale),ScaledHeight=(uint)Math.Ceiling(64*scale)
        };
        var bitmap=await decoder.GetSoftwareBitmapAsync(BitmapPixelFormat.Bgra8,BitmapAlphaMode.Premultiplied,
            transform,ExifOrientationMode.RespectExifOrientation,ColorManagementMode.ColorManageToSRgb);
        var source=new SoftwareBitmapSource();
        await source.SetBitmapAsync(bitmap);
        backing.Add(bitmap);
        return source;
    }
    private static StackPanel Panel(UIElement cell)=>(StackPanel)((Grid)cell).Children[0];
    private void Pick(object sender,RoutedEventArgs args)
    {
        var old=chosen;
        chosen=(int)((Button)sender).Tag;
        status.Text=$"Selected {chosen}";
        foreach (var id in new[]{old,chosen})
            if (id>=0 && Rows.TryGetElement(id) is Grid cell)
                ((TextBlock)((StackPanel)Panel(cell).Children[1]).Children[1]).Text=id==chosen?"Selected":"Album";
    }
    private async void Bind(ItemsRepeater sender,ItemsRepeaterElementPreparedEventArgs args)
    {
        var i=args.Index;
        var panel=Panel(args.Element);
        var photo=(Image)panel.Children[0];
        var text=(StackPanel)panel.Children[1];
        ((TextBlock)text.Children[0]).Text=$"Photo {i}";
        ((TextBlock)text.Children[1]).Text=chosen==i?"Selected":"Album";
        var pick=(Button)panel.Children[2];
        pick.Tag=i;
        pick.Click+=Pick;
        photo.Tag=i;
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(photo,$"Photo {i}");
        var k=i/2%16;
        if (!pictures.TryGetValue(k,out var task))
            pictures[k]=task=Load(k,Scroll.XamlRoot?.RasterizationScale ?? 1);
        var image=await task;
        if (photo.Tag is int current && current==i) photo.Source=image;
    }
    private void Release(ItemsRepeater sender, ItemsRepeaterElementClearingEventArgs args)
    {
        var panel=Panel(args.Element);
        ((Button)panel.Children[2]).Click-=Pick;
        var photo=(Image)panel.Children[0];
        photo.Tag=null;
        photo.Source=null;
    }
    public void Dispose()
    {
        Rows.ItemsSource=null;
        Rows.ElementPrepared-=Bind;
        Rows.ElementClearing-=Release;
        pictures.Clear();
        client.Dispose();
    }
}
