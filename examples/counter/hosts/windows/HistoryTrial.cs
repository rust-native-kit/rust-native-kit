using System.Collections;
using System.Collections.Specialized;
using System.Diagnostics;
using System.Text.Json;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Markup;
using Microsoft.UI.Xaml.Media;
using RustNativeKit;
using Windows.Foundation;

namespace Counter;

// ChangeView can complete on a later layout pass. Issue each operation on
// the dispatcher and observe both offsets at actual rendering boundaries.
// Counts include a partially clipped first cell in both directions.
internal sealed partial class HistoryTrial(Grid root)
{
    private const int Warm = 32, Measured = 192, Every = 8, Total = Warm + Measured;
    private const int Start = 50_000 * 48 + 19;
    private ScrollViewer scroll = null!;
    private ItemsRepeater rows = null!;
    private IInvokeProvider older = null!;
    private int first = 1_000_000;
    private int y = Start;
    private int step;
    private int renders;
    private long begin, moved;
    private double startCpu;
    private readonly Process process = Process.GetCurrentProcess();
    private readonly Stopwatch clock = Stopwatch.StartNew();
    private long Now => clock.Elapsed.Ticks * 100;
    private readonly long[] starts = new long[Total + 1];
    private readonly long[] motion = new long[Total];
    private readonly long[] ready = new long[Total];
    private readonly int[] draws = new int[Total];
    private readonly TaskCompletionSource<bool> finished = new(TaskCreationOptions.RunContinuationsAsynchronously);
    private enum Phase { Queued, Scroll, Page }
    private Phase state;

    private void Verify(string phase)
    {
        var index = y / 48;
        var label = rows.TryGetElement(index) as TextBlock;
        var slot = label == null ? default : LayoutInformation.GetLayoutSlot(label);
        if (scroll.VerticalOffset != y || slot.Y != index * 48 || slot.Height != 48 ||
            label?.Text != $"{first + index} · 메시지")
            throw new InvalidOperationException(
                $"{phase} {step}, expected {first + index} at {y} ({index * 48}+48), " +
                $"observed {label?.Text ?? "<missing>"} at {scroll.VerticalOffset} ({slot.Y}+{slot.Height})");
    }

    private void Schedule()
    {
        state = Phase.Queued;
        if (!scroll.DispatcherQueue.TryEnqueue(() =>
        {
            if (finished.Task.IsCompleted) return;
            try
            {
                Verify("settled");
                if (step == Warm) startCpu = process.TotalProcessorTime.TotalMilliseconds;
                starts[step] = Now;
                if (step == Total)
                {
                    finished.SetResult(true);
                    return;
                }
                y += step < Warm + Measured / 2 ? 16 : -16;
                renders = 0;
                begin = starts[step];
                state = Phase.Scroll;
                if (!scroll.ChangeView(null, y, null, true))
                    throw new InvalidOperationException($"Scroll request rejected at {step}");
            }
            catch (Exception e) { finished.TrySetException(e); }
        })) throw new InvalidOperationException("Dispatcher closed");
    }

    private void Render(object? sender, object args)
    {
        if (state == Phase.Queued || finished.Task.IsCompleted) return;
        try
        {
            if (++renders > 20)
                throw new TimeoutException($"{state} {step} offset {scroll.VerticalOffset}, expected {y}");
            if (scroll.VerticalOffset != y) return;
            var end = Now;
            Verify(state.ToString());
            if (state == Phase.Scroll)
            {
                moved = end;
                if (step % Every == 0)
                {
                    state = Phase.Page;
                    first -= 100;
                    y += 4800;
                    older.Invoke();
                    return;
                }
            }
            if (scroll.ExtentHeight != (1_100_000 - first) * 48)
                throw new InvalidOperationException($"Wrong extent at step {step}");
            motion[step] = moved - begin;
            ready[step] = end - begin;
            draws[step] = renders;
            step++;
            Schedule();
        }
        catch (Exception e) { finished.TrySetException(e); }
    }

    internal async Task Run(bool kit, Action<Grid> open, Action close)
    {
        await Task.Delay(200);
        if (kit)
        {
            open(root);
            var list = (RnkitList)((StackPanel)root.Children.Single()).Children[0];
            (rows, scroll) = (list.Rows, list.Scroll);
        }
        else (rows, scroll) = Direct(root);
        var column = (StackPanel)root.Children.Single();
        var actions = (StackPanel)column.Children[1];
        var peer = new ButtonAutomationPeer((Button)actions.Children[0]);
        older = (IInvokeProvider)peer.GetPattern(PatternInterface.Invoke);
        for (int i = 0; i < 300 && scroll.ExtentHeight == 0; i++) await Task.Delay(10);
        if (scroll.ExtentHeight != 4_800_000 || scroll.ViewportHeight != 192)
            throw new InvalidOperationException($"Unexpected height {scroll.ExtentHeight}/{scroll.ViewportHeight}");
        scroll.ChangeView(null, Start, null, true);
        await Task.Delay(350);
        Verify("start");
        CompositionTarget.Rendering += Render;
        try
        {
            Schedule();
            await finished.Task.WaitAsync(TimeSpan.FromSeconds(30));
        }
        finally { CompositionTarget.Rendering -= Render; }
        var cpu = process.TotalProcessorTime.TotalMilliseconds - startCpu;
        process.Refresh();
        var report = new
        {
            mode = kit ? "rnkit" : "native", platform = "windows", count = 1_100_000 - first,
            warmup = Warm, every = Every, page = 100, row = 48, width = scroll.ActualWidth,
            height = scroll.ViewportHeight, scale = scroll.XamlRoot.RasterizationScale, cpuMs = cpu,
            workingSetKB = process.WorkingSet64 / 1024, elapsedNs = starts[Total] - starts[Warm],
            tickNs = starts[Warm..Total].Select(t => t - starts[Warm]).ToArray(),
            motionNs = motion[Warm..], readyNs = ready[Warm..], draws = draws[Warm..],
            verified = step
        };
        if (kit) close();
        root.Children.Clear();
        PhotoTrial.Log("TRIAL " + JsonSerializer.Serialize(report));
    }

    // A fixed-height reference with the same virtualized controls. Message
    // IDs are contiguous here. RNKit supports general IDs and variable heights.
    private static (ItemsRepeater, ScrollViewer) Direct(Grid root)
    {
        var messages = new Messages();
        var layout = new FixedRows();
        var rows = new ItemsRepeater
        {
            VerticalCacheLength = 0,
            Layout = layout,
            ItemTemplate = (DataTemplate)XamlReader.Load("""
                <DataTemplate xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation">
                  <TextBlock VerticalAlignment="Center" TextTrimming="CharacterEllipsis"/>
                </DataTemplate>
                """)
        };
        rows.ElementPrepared += (_, e) =>
            ((TextBlock)e.Element).Text = $"{messages.First + e.Index} · 메시지";
        rows.ItemsSource = messages;
        var scroll = new ScrollViewer
        {
            Width = 300, Height = 192, Content = rows,
            HorizontalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Auto
        };
        scroll.ViewChanged += (_, e) => { if (!e.IsIntermediate) layout.Requested = null; };
        var column = new StackPanel { Spacing = 8, HorizontalAlignment = HorizontalAlignment.Center,
            VerticalAlignment = VerticalAlignment.Center };
        column.Children.Add(scroll);
        var actions = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4 };
        foreach (var title in new[] { "Older", "Grow", "Edit", "New", "End" })
            actions.Children.Add(new Button { Content = title, MinHeight = 48, MinWidth = 48 });
        ((Button)actions.Children[0]).Click += (_, _) =>
        {
            var target = scroll.VerticalOffset + 4800;
            layout.Requested = target;
            messages.Prepend();
            rows.InvalidateMeasure();
            scroll.UpdateLayout();
            if (scroll.VerticalOffset == target || !scroll.ChangeView(null, target, null, true))
                layout.Requested = null;
        };
        column.Children.Add(actions);
        column.Children.Add(new TextBox { PlaceholderText = "메시지", Width = 300, MinHeight = 48 });
        column.Children.Add(new TextBlock());
        root.Children.Add(column);
        return (rows, scroll);
    }

    private sealed partial class FixedRows : VirtualizingLayout
    {
        private int start, end;
        internal double? Requested;
        protected override Size MeasureOverride(VirtualizingLayoutContext context, Size available)
        {
            var rect = context.RealizationRect;
            if (Requested is double target) rect.Y = target;
            start = Math.Max(0, (int)(rect.Y / 48));
            end = Math.Min(context.ItemCount, (int)Math.Ceiling(rect.Bottom / 48));
            for (int i = start; i < end; ++i)
                context.GetOrCreateElementAt(i).Measure(new Size(300, 48));
            return new Size(300, context.ItemCount * 48);
        }
        protected override Size ArrangeOverride(VirtualizingLayoutContext context, Size finalSize)
        {
            for (int i = start; i < end; ++i)
                context.GetOrCreateElementAt(i).Arrange(new Rect(0, i * 48, finalSize.Width, 48));
            return finalSize;
        }
    }

    private sealed partial class Messages : IList, INotifyCollectionChanged
    {
        public int First { get; private set; } = 1_000_000;
        public int Count => 1_100_000 - First;
        public event NotifyCollectionChangedEventHandler? CollectionChanged;
        public void Prepend()
        {
            First -= 100;
            CollectionChanged?.Invoke(this, new NotifyCollectionChangedEventArgs(
                NotifyCollectionChangedAction.Add, Enumerable.Range(First, 100).ToArray(), 0));
        }
        public object? this[int i]
        {
            get => (uint)i < Count ? First + i : throw new ArgumentOutOfRangeException(nameof(i));
            set => throw new NotSupportedException();
        }
        public bool IsReadOnly => true;
        public bool IsFixedSize => false;
        public bool IsSynchronized => false;
        public object SyncRoot => this;
        public IEnumerator GetEnumerator() => Enumerable.Range(First, Count).GetEnumerator();
        public int IndexOf(object? item) => item is int n && (uint)(n - First) < Count ? n - First : -1;
        public bool Contains(object? item) => IndexOf(item) >= 0;
        public void CopyTo(Array array, int index)
        {
            for (int i = 0; i < Count; i++) array.SetValue(First + i, index + i);
        }
        public int Add(object? item) => throw new NotSupportedException();
        public void Clear() => throw new NotSupportedException();
        public void Insert(int i, object? item) => throw new NotSupportedException();
        public void Remove(object? item) => throw new NotSupportedException();
        public void RemoveAt(int i) => throw new NotSupportedException();
    }
}
