using System.Collections;
using System.Collections.Specialized;
using System.Globalization;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Markup;
using Windows.Foundation;

namespace RustNativeKit;

internal sealed partial class RnkitList : Grid
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate IntPtr Create(ulong token, ushort width, ushort height);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Notify(IntPtr view, int kind, int index, long offset, int delta, byte flag);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void Register(Create create, Notify notify);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int CountRows(ulong token);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate ulong KeyAt(ulong token, int index);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int KeyIndex(ulong token, ulong key);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate double OffsetAfter(ulong token, int kind, int index, long offset, int delta, byte flag, double current, double viewport);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate long Offset(ulong token, int index);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int IndexAt(ulong token, long offset);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate IntPtr RowText(ulong token, int index);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void FreeText(IntPtr text);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate byte Custom(ulong token);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate ulong BindRow(ulong token, int index, IntPtr panel);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void RecycleRow(ulong token, ulong slot);
    private static Custom rnkit_list_custom = null!;
    private static BindRow rnkit_win_list_bind = null!;
    private static RecycleRow rnkit_list_recycle = null!;

    // The application supplies its own module. Keep delegates alive for the dispatcher lifetime.
    private static CountRows rnkit_list_count = null!;
    private static KeyAt rnkit_list_key = null!;
    private static KeyIndex rnkit_list_index = null!;
    private static OffsetAfter rnkit_list_offset = null!;
    private static Offset rnkit_list_top = null!;
    private static IndexAt rnkit_list_at = null!;
    private static RowText rnkit_list_text = null!;
    private static FreeText rnkit_list_free = null!;

    private static readonly Create Factory = (token, width, height) =>
    {
        try { return WinRT.MarshalInspectable<object>.FromManaged(new RnkitList(token, width, height)); }
        catch (Exception e) { Console.Error.WriteLine(e); return IntPtr.Zero; }
    };
    private static readonly Notify Changed = (ptr, kind, index, offset, delta, flag) =>
    {
        try { ((RnkitList)WinRT.MarshalInspectable<object>.FromAbi(ptr)).Apply(kind,index,offset,delta,flag != 0); }
        catch (Exception e) { Console.Error.WriteLine(e); }
    };
    public static void Install(IntPtr module)
    {
        T Export<T>(string name) where T : Delegate =>
            Marshal.GetDelegateForFunctionPointer<T>(NativeLibrary.GetExport(module, name));
        rnkit_list_custom = Export<Custom>(nameof(rnkit_list_custom));
        rnkit_win_list_bind = Export<BindRow>(nameof(rnkit_win_list_bind));
        rnkit_list_recycle = Export<RecycleRow>(nameof(rnkit_list_recycle));
        rnkit_list_count = Export<CountRows>(nameof(rnkit_list_count));
        rnkit_list_key = Export<KeyAt>(nameof(rnkit_list_key));
        rnkit_list_index = Export<KeyIndex>(nameof(rnkit_list_index));
        rnkit_list_offset = Export<OffsetAfter>(nameof(rnkit_list_offset));
        rnkit_list_top = Export<Offset>(nameof(rnkit_list_top));
        rnkit_list_at = Export<IndexAt>(nameof(rnkit_list_at));
        rnkit_list_text = Export<RowText>(nameof(rnkit_list_text));
        rnkit_list_free = Export<FreeText>(nameof(rnkit_list_free));
        Export<Register>("rnkit_win_list_install")(Factory, Changed);
    }

    // Only the keys requested by WinUI cross the bridge. Insert notifications
    // expose a slice of the Rust model even when importing a large page.
    private sealed partial class Indices(ulong token, int count, int start = 0) : IList, INotifyCollectionChanged, IKeyIndexMapping
    {
        public event NotifyCollectionChangedEventHandler? CollectionChanged;
        public int Count { get; private set; } = count;
        internal void Publish(int kind, int index, long offset)
        {
            int before = Count;
            Count = rnkit_list_count(token);
            var handler = CollectionChanged;
            if (handler == null) return;
            int insertion = kind == 1 ? 0 : kind == 2 ? before : index;
            var change = kind switch
            {
                1 or 2 or 5 => new NotifyCollectionChangedEventArgs(NotifyCollectionChangedAction.Add,
                    new Indices(token, Count - before, insertion), insertion),
                6 => new NotifyCollectionChangedEventArgs(NotifyCollectionChangedAction.Remove,
                    (object)unchecked((ulong)offset), index),
                // For moves, a keyed reset lets ItemsRepeater keep realized
                // elements by identity and update their layout positions.
                _ => new NotifyCollectionChangedEventArgs(NotifyCollectionChangedAction.Reset)
            };
            handler(this, change);
        }
        public object? this[int i] {
            get => (uint)i < (uint)Count ? rnkit_list_key(token, start+i) : throw new ArgumentOutOfRangeException(nameof(i));
            set => throw new NotSupportedException();
        }
        public bool IsReadOnly => true;
        public bool IsFixedSize => false;
        public bool IsSynchronized => false;
        public object SyncRoot => this;
        public IEnumerator GetEnumerator() { for (int i=0; i<Count; i++) yield return this[i]; }
        public int IndexOf(object? item)
        {
            if (item is not ulong key) return -1;
            int i = rnkit_list_index(token,key) - start;
            return (uint)i < (uint)Count ? i : -1;
        }
        public string KeyFromIndex(int index) => rnkit_list_key(token,start+index).ToString(CultureInfo.InvariantCulture);
        public int IndexFromKey(string key) =>
            ulong.TryParse(key, NumberStyles.None, CultureInfo.InvariantCulture, out var value) ? IndexOf(value) : -1;
        public bool Contains(object? item) => IndexOf(item) >= 0;
        public void CopyTo(Array array, int index) { for (int i=0; i<Count; i++) array.SetValue(this[i],index+i); }
        public int Add(object? item) => throw new NotSupportedException();
        public void Clear() => throw new NotSupportedException();
        public void Insert(int i, object? item) => throw new NotSupportedException();
        public void Remove(object? item) => throw new NotSupportedException();
        public void RemoveAt(int i) => throw new NotSupportedException();
    }

    private sealed partial class RowsLayout(ulong token, double initialWidth) : VirtualizingLayout
    {
        private int first, last;
        internal double? PendingOffset { get; set; }
        protected override Size MeasureOverride(VirtualizingLayoutContext context, Size availableSize)
        {
            var rect = context.RealizationRect;
            // While publishing a new extent, the ScrollViewer still reports
            // the old offset. Realize the viewport it will move to directly.
            if (PendingOffset is double target) rect.Y = target;
            var width = double.IsFinite(availableSize.Width) ? availableSize.Width : initialWidth;
            var total = rnkit_list_top(token,context.ItemCount);
            first = Math.Min(context.ItemCount,rnkit_list_at(token,(long)Math.Max(0,rect.Y)));
            last = first;
            while (last < context.ItemCount && rnkit_list_top(token,last) < rect.Bottom)
            {
                var height = rnkit_list_top(token,last+1)-rnkit_list_top(token,last);
                context.GetOrCreateElementAt(last).Measure(new Size(width,height));
                last++;
            }
            return new Size(width,total);
        }
        protected override Size ArrangeOverride(VirtualizingLayoutContext context, Size finalSize)
        {
            for (int i=first; i<Math.Min(last,context.ItemCount); i++)
            {
                var y = rnkit_list_top(token,i);
                context.GetOrCreateElementAt(i).Arrange(new Rect(0,y,finalSize.Width,rnkit_list_top(token,i+1)-y));
            }
            return finalSize;
        }
    }

    private readonly ulong token;
    private readonly double initialHeight;
    private readonly Indices slots;
    private readonly RowsLayout layout;
    internal readonly ItemsRepeater Rows = new();
    internal readonly ScrollViewer Scroll = new();
    internal int Binds { get; private set; }

    private RnkitList(ulong token, ushort width, ushort height)
    {
        this.token = token;
        Width = width;
        initialHeight = Height = height;
        // ItemsRepeater realizes a cache on either side of the viewport.
        // Clip the host too, including when rendered into a bitmap.
        Clip = new Microsoft.UI.Xaml.Media.RectangleGeometry { Rect = new Rect(0,0,width,height) };
        SizeChanged += static (sender, e) => {
            if (sender is RnkitList { Clip: Microsoft.UI.Xaml.Media.RectangleGeometry clip })
                clip.Rect = new Rect(0,0,e.NewSize.Width,e.NewSize.Height);
        };
        // Text rows need no off-screen realization. Keep the recycling
        // pool but request only cells intersecting the viewport.
        Rows.VerticalCacheLength = 0;
        Rows.Layout = layout = new RowsLayout(token,width);
        var custom = rnkit_list_custom(token) != 0;
        Rows.ItemTemplate = (DataTemplate)XamlReader.Load(custom ?
            "<DataTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation'><Grid/></DataTemplate>" :
            "<DataTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation'><TextBlock VerticalAlignment='Center' TextTrimming='CharacterEllipsis'/></DataTemplate>");
        var owner = new WeakReference<RnkitList>(this);
        Rows.ElementPrepared += (_, args) =>
        {
            if (owner.TryGetTarget(out var list)) list.Bind(args.Element,args.Index);
        };
        if (custom) Rows.ElementClearing += (_, args) =>
        {
            if (owner.TryGetTarget(out var list)) list.Recycle((Grid)args.Element);
        };
        Rows.ItemsSource = slots = new Indices(token, rnkit_list_count(token));
        // The native scrolling pane owns the UI Automation peer. Keep the
        // layout wrapper out of the tab order and forward changing metadata.
        Forward(AutomationProperties.AutomationIdProperty);
        Forward(AutomationProperties.NameProperty);
        Forward(AutomationProperties.HelpTextProperty);
        Forward(AutomationProperties.HeadingLevelProperty);
        // ChangeView may complete on a later layout pass, especially at
        // offset zero. Keep the target through intermediate measurements.
        Scroll.ViewChanged += static (sender, args) =>
        {
            if (sender is ScrollViewer scroll &&
                scroll.Content is ItemsRepeater { Layout: RowsLayout cells } repeater &&
                cells.PendingOffset is double wanted && !args.IsIntermediate)
            {
                cells.PendingOffset = null;
                if (Math.Abs(wanted - scroll.VerticalOffset) >= 1) repeater.InvalidateMeasure();
            }
        };
        Scroll.Content = Rows;
        Scroll.HorizontalScrollMode = ScrollMode.Disabled;
        Scroll.VerticalScrollBarVisibility = ScrollBarVisibility.Auto;
        Children.Add(Scroll);
    }

    private void Forward(DependencyProperty property) =>
        RegisterPropertyChangedCallback(property, static (owner, key) =>
            ((RnkitList)owner).Scroll.SetValue(key, owner.GetValue(key)));

    private void Recycle(Grid panel)
    {
        if (panel.Tag is ulong slot)
        {
            panel.Tag = null;
            rnkit_list_recycle(token, slot);
        }
    }

    private void Bind(UIElement cell, int index)
    {
        if (cell is Grid panel)
        {
            Recycle(panel);
            var ptr = WinRT.MarshalInspectable<object>.FromManaged(panel);
            try { panel.Tag = rnkit_win_list_bind(token, index, ptr); Binds++; }
            finally { Marshal.Release(ptr); }
            return;
        }
        var label = (TextBlock)cell;
        var str = rnkit_list_text(token,index);
        try { label.Text = Marshal.PtrToStringUTF8(str) ?? ""; Binds++; }
        finally { rnkit_list_free(str); }
    }

    private void Apply(int kind, int index, long offset, int delta, bool flag)
    {
        var current = layout.PendingOffset ?? Scroll.VerticalOffset;
        if (kind == 3 && delta == 0)
        {
            if (Rows.TryGetElement(index) is UIElement cell) Bind(cell,index);
            return;
        }
        // Height is Auto (NaN) in a weighted row or a filling viewport.
        var height = Scroll.ViewportHeight > 0 ? Scroll.ViewportHeight :
                     ActualHeight > 0 ? ActualHeight : initialHeight;
        var target = rnkit_list_offset(token,kind,index,offset,delta,(byte)(flag ? 1 : 0),current,height);
        var move = target != current;
        if (move) layout.PendingOffset = target;
        var requested = false;
        try
        {
            if (kind is 1 or 2 or >= 5) slots.Publish(kind,index,offset);
            if (kind != 4)
            {
                // Collection changes can move visible cells even when the
                // viewport offset stays constant. Recompute their rectangles.
                Rows.InvalidateMeasure();
                UpdateLayout();
            }
            // WinUI may choose a new anchor during UpdateLayout, even
            // when Rust deliberately kept the same absolute offset. Compare
            // with the actual viewport after layout, including removals.
            if (Scroll.VerticalOffset != target && (move || !layout.PendingOffset.HasValue))
            {
                move = true;
                layout.PendingOffset = target;
                requested = Scroll.ChangeView(null,target,null,true);
            }
        }
        finally
        {
            if (move && !requested && layout.PendingOffset.HasValue)
            {
                layout.PendingOffset = null;
                Rows.InvalidateMeasure();
            }
        }
    }
}
