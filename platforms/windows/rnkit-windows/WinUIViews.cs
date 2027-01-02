using System.Buffers.Binary;
using System.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Automation;

namespace RustNativeKit;

public sealed class WinUIViews : IDisposable
{
    public Grid Root { get; } = new();
    readonly Dictionary<ulong, FrameworkElement> controls = new();
    readonly Dictionary<ulong, TextBlock> framedLabels = new();
    FrameworkElement Inner(ulong id) => framedLabels.TryGetValue(id, out var label) ? label : controls[id];
    readonly Dictionary<ulong, byte> alignments = new();
    readonly Dictionary<ulong, Orientation> weighted = new();
    // Keep one native ContentDialog per XamlRoot. Each nested destination
    // retains its own child controls while the top one owns input.
    readonly Dictionary<ulong, (bool dismissible, string title)> destinations = new();
    readonly Stack<ulong> pages = new();
    ContentDialog? dialog;
    bool dialogShown;
    ulong cancelled;

    void ShowPresentation(ulong id)
    {
        if (dialog == null)
        {
            dialog = new ContentDialog();
            dialog.Closing += Closing;
            dialog.Closed += Closed;
            // Subscribing after load can temporarily clear IsLoaded on WinUI.
            if (!Root.IsLoaded) Root.Loaded += RootLoaded;
        }
        pages.Push(id);
        RefreshPresentation();
    }

    void RefreshPresentation()
    {
        if (dialog == null) return;
        if (!pages.TryPeek(out var id))
        {
            if (dialogShown) dialog.Hide();
            dialog.Content = null;
            return;
        }
        dialog.Title = destinations[id].title;
        dialog.Content = controls[id];
        if (!dialogShown && Root.IsLoaded)
        {
            dialog.XamlRoot = Root.XamlRoot;
            _ = dialog.ShowAsync();
            dialogShown = true;
        }
    }

    void RootLoaded(object sender, RoutedEventArgs args)
    {
        Root.Loaded -= RootLoaded;
        RefreshPresentation();
    }

    void Closing(ContentDialog sender, ContentDialogClosingEventArgs args)
    {
        if (!pages.TryPeek(out var id)) return;
        if (destinations[id].dismissible) cancelled = id;
        else args.Cancel = true;
    }

    void Closed(ContentDialog sender, ContentDialogClosedEventArgs args)
    {
        dialogShown = false;
        var id = cancelled;
        cancelled = 0;
        if (id != 0 && pages.TryPeek(out var top) && id == top) pressed(id);
        else if (pages.Count > 0) RefreshPresentation();
    }
    readonly Action<ulong> pressed;
    readonly Action<ulong,uint,uint>? scrolled;
    readonly Action<ulong,byte>? interaction;
    readonly Action<ulong,ushort>? adjusted;
    ulong writingLevel;
    readonly HashSet<Button> styled = new();
    readonly Dictionary<Button, List<(DependencyProperty property,long token)>> actions = new();
    readonly Dictionary<ulong, ContentControl> contentParents = new();

    readonly Action<ulong, string?>? edited;
    readonly HashSet<ulong> composing = new();

    public WinUIViews(Action<ulong> pressed, Action<ulong, string?>? edited = null, Action<ulong,uint,uint>? scrolled = null, Action<ulong,byte>? interaction = null, Action<ulong,ushort>? adjusted = null)
    {
        this.pressed = pressed;
        this.interaction = interaction;
        this.adjusted = adjusted;
        this.scrolled = scrolled;
        this.edited = edited;
    }

    void Toggled(object sender, RoutedEventArgs args)
    {
        var toggle = (ToggleSwitch)sender;
        var id = (ulong)toggle.Tag;
        if (writingLevel != id) adjusted?.Invoke(id, toggle.IsOn ? (ushort)1 : (ushort)0);
    }
    void Moved(object sender, Microsoft.UI.Xaml.Controls.Primitives.RangeBaseValueChangedEventArgs args)
    {
        var id = (ulong)((Slider)sender).Tag;
        if (writingLevel != id) adjusted?.Invoke(id, (ushort)Math.Round(args.NewValue));
    }
    // RNKit includes the border in each content inset. WinUI counts it separately.
    static Thickness AdjustPadding(Thickness value, double delta) => new(
        Math.Max(0, value.Left + delta),
        Math.Max(0, value.Top + delta),
        Math.Max(0, value.Right + delta),
        Math.Max(0, value.Bottom + delta));

    static void Decorate(FrameworkElement view, ulong colors, ulong edge, ulong options)
    {
        var axis = (byte)options;
        var elevation = (ushort)(options >> 8);
        var width = (ushort)(edge >> 32);
        var radius = new CornerRadius((ushort)(edge >> 48));
        var stroke = Brush((uint)edge);
        var first = Brush((uint)colors);
        Brush background = first;
        if (axis != 0)
        {
            var start = axis switch
            {
                2 => new Windows.Foundation.Point(0, .5),
                3 => new Windows.Foundation.Point(0, 0),
                4 => new Windows.Foundation.Point(0, 1),
                _ => new Windows.Foundation.Point(.5, 0),
            };
            var fill = new LinearGradientBrush {
                StartPoint = start, EndPoint = new Windows.Foundation.Point(1-start.X,1-start.Y)
            };
            fill.GradientStops.Add(new GradientStop { Color = first.Color, Offset = 0 });
            fill.GradientStops.Add(new GradientStop { Color = Brush((uint)(colors >> 32)).Color, Offset = 1 });
            background = fill;
        }
        if (view is Grid grid)
        {
            grid.Background = background;
            grid.CornerRadius = radius;
            if (grid.BorderThickness.Left != width)
            {
                grid.Padding = AdjustPadding(grid.Padding, grid.BorderThickness.Left - width);
                grid.BorderThickness = new Thickness(width);
            }
            if (width > 0) grid.BorderBrush = stroke;
        }
        else if (view is StackPanel panel)
        {
            panel.Background = background;
            panel.CornerRadius = radius;
            if (panel.BorderThickness.Left != width)
            {
                panel.Padding = AdjustPadding(panel.Padding, panel.BorderThickness.Left - width);
                panel.BorderThickness = new Thickness(width);
            }
            if (width > 0) panel.BorderBrush = stroke;
        }
        var translation = view.Translation;
        if (translation.Z != elevation)
        {
            if (elevation == 0) view.Shadow = null;
            else if (translation.Z == 0) view.Shadow = new ThemeShadow();
            translation.Z = elevation;
            view.Translation = translation;
        }
    }

    void Typography(ulong id, ulong word)
    {
        var label = (TextBlock)Inner(id);
        if (framedLabels.ContainsKey(id))
            label.VerticalAlignment = ((word >> 51) & 3) switch
            {
                1 => VerticalAlignment.Top,
                3 => VerticalAlignment.Bottom,
                _ => VerticalAlignment.Center,
            };
        var limit = (ushort)(word >> 32);
        var flags = (byte)(word >> 48);
        label.FontSize = (ushort)word;
        label.FontWeight = new Windows.UI.Text.FontWeight { Weight = (ushort)(word >> 16) };
        label.TextAlignment = (flags & 3) switch
        {
            1 => TextAlignment.Start,
            3 => TextAlignment.End,
            _ => TextAlignment.Center,
        };
        label.MaxLines = limit;
        label.TextWrapping = limit == 1 ? TextWrapping.NoWrap : TextWrapping.Wrap;
        label.TextTrimming = (flags & 4) != 0 ? TextTrimming.CharacterEllipsis : TextTrimming.Clip;
    }

    void Submit(object sender, Microsoft.UI.Xaml.Input.KeyRoutedEventArgs args)
    {
        if (args.Handled || args.Key != Windows.System.VirtualKey.Enter) return;
        var id = (ulong)((TextBox)sender).Tag;
        if (composing.Contains(id)) return;
        args.Handled = true;
        if (!args.KeyStatus.WasKeyDown) pressed(id);
    }

    void FieldCommand(TextBox field, byte action)
    {
        if (action == 4)
        {
            field.KeyDown -= Submit;
            field.KeyDown += Submit;
        }
        else if (action == 2)
        {
            if (field.FocusState == FocusState.Unfocused) return;
            bool stop = Root.IsTabStop;
            Root.IsTabStop = true;
            try { Root.Focus(FocusState.Programmatic); }
            finally { Root.IsTabStop = stop; }
        }
        else if (field.Focus(FocusState.Programmatic) && action == 3) field.SelectAll();
    }

    void SetLevel(ulong id, ushort value)
    {
        var previous = writingLevel;
        writingLevel = id;
        try
        {
            switch (controls[id])
            {
                case ToggleSwitch toggle: toggle.IsOn = value != 0; break;
                case Slider slider: slider.Value = value; break;
                case ProgressBar bar: bar.Value = value; break;
            }
        }
        finally { writingLevel = previous; }
    }

    void Started(TextBox box, TextCompositionStartedEventArgs args)
    {
        var id = (ulong)box.Tag;
        composing.Add(id);
        edited?.Invoke(id, null);
    }

    void Ended(TextBox box, TextCompositionEndedEventArgs args)
    {
        var id = (ulong)box.Tag;
        composing.Remove(id);
        edited?.Invoke(id, box.Text.ReplaceLineEndings("\n"));
    }

    void Changed(object sender, TextChangedEventArgs args)
    {
        var box = (TextBox)sender;
        var id = (ulong)box.Tag;
        if (!composing.Contains(id)) edited?.Invoke(id, box.Text.ReplaceLineEndings("\n"));
    }

    void Disconnect(TextBox box)
    {
        box.TextCompositionStarted -= Started;
        box.TextCompositionEnded -= Ended;
        box.TextChanged -= Changed;
        box.KeyDown -= Submit;
        composing.Remove((ulong)box.Tag);
    }

    static string ReadString(ref ReadOnlySpan<byte> bytes)
    {
        int length = BinaryPrimitives.ReadInt32LittleEndian(bytes);
        string value = Encoding.UTF8.GetString(bytes.Slice(4, length));
        bytes = bytes[(length + 4)..];
        return value;
    }

    public void Apply(ReadOnlySpan<byte> bytes)
    {
        while (!bytes.IsEmpty)
        {
            var tag = bytes[0];
            var op = (byte)(tag & 15);
            ulong id = BinaryPrimitives.ReadUInt64LittleEndian(bytes[1..]);
            bytes = bytes[9..];
            if (tag == 15) { op = bytes[0]; bytes = bytes[1..]; }
            switch (op)
            {
                case 28:
                {
                    var flags = bytes[0];
                    bytes = bytes[1..];
                    var targetView = Inner(id);
                    if ((flags & 1) != 0) AutomationProperties.SetName(targetView, ReadString(ref bytes));
                    if ((flags & 2) != 0) AutomationProperties.SetHelpText(targetView, ReadString(ref bytes));
                    if ((flags & 4) != 0)
                    {
                        if (targetView != controls[id])
                        {
                            var frame = (Grid)controls[id];
                            frame.Background ??= new SolidColorBrush(Microsoft.UI.Colors.Transparent);
                            AutomationProperties.SetLabeledBy(frame, targetView);
                        }
                        AutomationProperties.SetAutomationId(controls[id], ReadString(ref bytes));
                    }
                    if ((flags >> 3) != 0)
                        AutomationProperties.SetHeadingLevel(targetView,
                            (Microsoft.UI.Xaml.Automation.Peers.AutomationHeadingLevel)(flags >> 3));
                    break;
                }
                case 27:
                    var padding = new Thickness(
                        BinaryPrimitives.ReadUInt16LittleEndian(bytes),
                        BinaryPrimitives.ReadUInt16LittleEndian(bytes[2..]),
                        BinaryPrimitives.ReadUInt16LittleEndian(bytes[4..]),
                        BinaryPrimitives.ReadUInt16LittleEndian(bytes[6..]));
                    var hasSpacing = (bytes[8] & 128) != 0;
                    var alignment = (byte)(bytes[8] & 127);
                    var spacing = hasSpacing ? BinaryPrimitives.ReadUInt16LittleEndian(bytes[9..]) : 0;
                    if (controls[id] is StackPanel panel)
                    {
                        panel.Padding = AdjustPadding(padding, -panel.BorderThickness.Left);
                        panel.Spacing = spacing;
                    }
                    else if (controls[id] is Button button)
                        button.Padding = padding;
                    else
                    {
                        var grid = (Grid)controls[id];
                        grid.Padding = AdjustPadding(padding, -grid.BorderThickness.Left);
                        if (weighted.TryGetValue(id, out var axis))
                        {
                            if (axis == Orientation.Horizontal) grid.ColumnSpacing = spacing;
                            else grid.RowSpacing = spacing;
                        }
                    }
                    if (alignment != 2) alignments[id] = alignment;
                    bytes = bytes[(hasSpacing ? 11 : 9)..];
                    break;
                case 26:
                    Decorate(controls[id], BinaryPrimitives.ReadUInt64LittleEndian(bytes),
                        BinaryPrimitives.ReadUInt64LittleEndian(bytes[8..]), BinaryPrimitives.ReadUInt64LittleEndian(bytes[16..]));
                    bytes = bytes[24..];
                    break;
                case 25:
                    Typography(id, BinaryPrimitives.ReadUInt64LittleEndian(bytes));
                    bytes = bytes[8..];
                    break;
                case 24:
                    FieldCommand((TextBox)controls[id], bytes[0]);
                    bytes = bytes[1..];
                    break;
                case 19:
                    SetLevel(id, BinaryPrimitives.ReadUInt16LittleEndian(bytes));
                    bytes = bytes[2..];
                    break;
                case 22:
                    ShowPresentation(id);
                    break;
                case 23:
                case 21:
                case 20:
                case 16:
                case 17:
                case 18:
                case 14:
                case 12:
                case 10:
                case 9:
                case >= 1 and <= 4:
                    var placement = tag >> 4;
                    var extended = tag == 15 || placement == 15;
                    var record = bytes;
                    bytes = bytes[16..];
                    if (extended)
                    {
                        placement = bytes[0];
                        bytes = bytes[1..];
                        if ((placement & 15) == 15)
                        {
                            var extra = bytes[0];
                            bytes = bytes[1..];
                            placement = (placement & 240) | (extra & 15) | ((extra & 48) << 4);
                        }
                    }
                    var weight = (placement & 64) != 0 ? BinaryPrimitives.ReadUInt16LittleEndian(bytes) : 0;
                    Create(op, placement, id, BinaryPrimitives.ReadUInt64LittleEndian(record), record.Slice(8, 8), weight);
                    if (extended)
                    {
                        if (weight == 0) controls[id].Margin = new Thickness(
                            BinaryPrimitives.ReadUInt16LittleEndian(bytes),
                            BinaryPrimitives.ReadUInt16LittleEndian(bytes[2..]),
                            BinaryPrimitives.ReadUInt16LittleEndian(bytes[4..]),
                            BinaryPrimitives.ReadUInt16LittleEndian(bytes[6..]));
                        bytes = bytes[8..];
                    }
                    if (op == 9 || op == 20)
                    {
                        var size = BinaryPrimitives.ReadInt32LittleEndian(bytes);
                        ((TextBox)controls[id]).PlaceholderText = Encoding.UTF8.GetString(bytes.Slice(4, size));
                        bytes = bytes[(4 + size)..];
                    }
                    break;
                case 13:
                    Jump((ScrollViewer)controls[id], BinaryPrimitives.ReadInt64LittleEndian(bytes));
                    bytes = bytes[8..];
                    break;
                case 11:
                    var element = controls[id];
                    var x = BinaryPrimitives.ReadSingleLittleEndian(bytes);
                    var y = BinaryPrimitives.ReadSingleLittleEndian(bytes[4..]);
                    element.Translation = new System.Numerics.Vector3(
                        element.FlowDirection == FlowDirection.RightToLeft ? -x : x, y, element.Translation.Z);
                    bytes = bytes[8..];
                    break;
                case 5:
                    var text = ReadString(ref bytes);
                    if (destinations.TryGetValue(id, out var dest)) destinations[id] = (dest.dismissible, text);
                    else if (controls[id] is ToggleSwitch or Slider or ProgressBar) AutomationProperties.SetName(controls[id],text);
                    else if (controls[id] is Button action && actions.ContainsKey(action) && !styled.Contains(action)) AutomationProperties.SetName(action, text);
                    else if (controls[id] is Button button) button.Content = text;
                    else if (controls[id] is TextBox box)
                    {
                        if (box.Text == text) break;
                        var start = Math.Clamp(box.SelectionStart + text.Length - box.Text.Length, 0, text.Length);
                        if (start < text.Length && start > 0 && char.IsLowSurrogate(text[start])) start--;
                        var count = Math.Min(box.SelectionLength, text.Length - start);
                        box.Text = text;
                        box.Select(start, count);
                    }
                    else ((TextBlock)Inner(id)).Text = text;
                    break;
                case 6:
                    ((Control)controls[id]).IsEnabled = bytes[0] != 0;
                    bytes = bytes[1..];
                    break;
                case 7:
                    var control = controls[id];
                    if (control is ToggleSwitch toggle) toggle.Toggled -= Toggled;
                    if (control is Slider slider) slider.ValueChanged -= Moved;
                    if (control is TextBox field) Disconnect(field);
                    if (control is Button old) DisconnectButton(old);
                    if (control is ScrollViewer viewport) viewport.ViewChanged -= Scrolled;
                    if (destinations.Remove(id))
                    {
                        if (pages.TryPeek(out var top) && top == id)
                        {
                            pages.Pop();
                            RefreshPresentation();
                        }
                    }
                    else if (contentParents.Remove(id, out var owner)) owner.Content = null;
                    else ((Panel)control.Parent).Children.Remove(control);
                    weighted.Remove(id);
                    alignments.Remove(id);
                    framedLabels.Remove(id);
                    controls.Remove(id);
                    break;
                case 8:
                    Paint(Inner(id), BinaryPrimitives.ReadUInt32LittleEndian(bytes),
                        BinaryPrimitives.ReadUInt32LittleEndian(bytes[4..]),
                        BinaryPrimitives.ReadUInt16LittleEndian(bytes[8..]));
                    bytes = bytes[10..];
                    break;
                default:
                    throw new InvalidDataException($"Unknown RNKit command {op}");
            }
        }
    }

    static SolidColorBrush Brush(uint argb) => new(Windows.UI.Color.FromArgb(
        (byte)(argb >> 24), (byte)(argb >> 16), (byte)(argb >> 8), (byte)argb));

    void Paint(FrameworkElement element, uint fill, uint ink, ushort radius)
    {
        if (element is Control button)
        {
            if (button is Button b && styled.Contains(b)) {
                if (ink == 0) b.ClearValue(Control.ForegroundProperty);
                if (fill == 0) {
                    b.ClearValue(Control.BackgroundProperty);
                    b.ClearValue(Control.CornerRadiusProperty);
                }
            }
            if (ink != 0) button.Foreground = Brush(ink);
            if (fill != 0)
            {
                button.Background = Brush(fill);
                button.CornerRadius = new CornerRadius(radius);
            }
        }
        else if (element is TextBlock label && ink != 0) label.Foreground = Brush(ink);
        else if (element is Grid grid && fill != 0)
        {
            grid.Background = Brush(fill);
            grid.CornerRadius = new CornerRadius(radius);
        }
        else if (element is StackPanel stack && fill != 0)
        {
            stack.Background = Brush(fill);
            stack.CornerRadius = new CornerRadius(radius);
        }
    }

    void Scrolled(object? sender, ScrollViewerViewChangedEventArgs args)
    {
        if (sender is not ScrollViewer view) return;
        var x = view.HorizontalScrollMode == ScrollMode.Enabled;
        var offset = x ? view.HorizontalOffset : view.VerticalOffset;
        var max = x ? view.ScrollableWidth : view.ScrollableHeight;
        scrolled?.Invoke((ulong)view.Tag, (uint)Math.Round(offset), (uint)Math.Round(max));
    }

    static void Jump(ScrollViewer view, long value)
    {
        void Apply()
        {
            view.UpdateLayout();
            var x = view.HorizontalScrollMode == ScrollMode.Enabled;
            var max = x ? view.ScrollableWidth : view.ScrollableHeight;
            var pos = value < 0 ? max : Math.Min(max, value);
            view.ChangeView(x ? pos : null, x ? null : pos, null, true);
        }
        void Ready(object sender, RoutedEventArgs e)
        {
            view.Loaded -= Ready;
            Apply();
        }
        if (view.IsLoaded) Apply();
        else view.Loaded += Ready;
    }

    ScrollViewer Viewport(ulong id, int flags)
    {
        var x = (flags & 1) != 0;
        var bar = (flags & 2) != 0 ? ScrollBarVisibility.Auto : ScrollBarVisibility.Hidden;
        var view = new ScrollViewer {
            Tag = id,
            IsHorizontalScrollChainingEnabled = (flags & 16) != 0,
            IsVerticalScrollChainingEnabled = (flags & 16) != 0,
            HorizontalScrollMode = x ? ScrollMode.Enabled : ScrollMode.Disabled,
            VerticalScrollMode = x ? ScrollMode.Disabled : ScrollMode.Enabled,
            HorizontalScrollBarVisibility = x ? bar : ScrollBarVisibility.Disabled,
            VerticalScrollBarVisibility = x ? ScrollBarVisibility.Disabled : bar,
            HorizontalContentAlignment = HorizontalAlignment.Left,
            VerticalContentAlignment = VerticalAlignment.Top,
        };
        if ((flags & 4) != 0) view.ViewChanged += Scrolled;
        return view;
    }

    ControlTemplate? actionTemplate;
    static ControlTemplate CreateActionTemplate()
    {
        using var resource=typeof(WinUIViews).Assembly.GetManifestResourceStream("RustNativeKit.Action.xaml")
            ?? throw new InvalidOperationException("Missing RNKit action template");
        using var text=new System.IO.StreamReader(resource);
        return (ControlTemplate)Microsoft.UI.Xaml.Markup.XamlReader.Load(text.ReadToEnd());
    }

    Button ActionButton(ulong id, bool observe, bool hasTitle = false)
    {
        var button = hasTitle ? new Button { Tag = id } : new Button {
            Tag = id, Padding = new Thickness(0), BorderThickness = new Thickness(0),
            HorizontalContentAlignment = HorizontalAlignment.Center,
            VerticalContentAlignment = VerticalAlignment.Center,
            Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent)
        };
        button.Template = actionTemplate ??= CreateActionTemplate();
        button.UseSystemFocusVisuals = true;
        button.BorderThickness = new Thickness(0);
        var keys = new List<(DependencyProperty,long)>();
        actions.Add(button, keys);
        if (hasTitle) styled.Add(button);
        if (observe) {
            void Watch(DependencyProperty property, Func<Button,bool> read, byte on, byte off)
            {
                long key = button.RegisterPropertyChangedCallback(property,
                    (obj, _) => interaction?.Invoke(id, read((Button)obj) ? on : off));
                keys.Add((property,key));
            }
            Watch(Button.IsPressedProperty, b => b.IsPressed, 1, 2);
            Watch(Button.IsPointerOverProperty, b => b.IsPointerOver, 3, 4);
            Watch(UIElement.FocusStateProperty, b => b.FocusState != FocusState.Unfocused, 5, 6);
        }
        return button;
    }

    void DisconnectButton(Button button)
    {
        styled.Remove(button);
        button.Click -= OnClick;
        if (actions.Remove(button, out var keys))
            foreach (var (property, token) in keys) button.UnregisterPropertyChangedCallback(property, token);
    }

    void Create(byte op, int placement, ulong id, ulong parent, ReadOnlySpan<byte> layout, int weight)
    {
        FrameworkElement control = op switch
        {
            1 or 2 when (placement & 128) != 0 => new Grid {
                RowSpacing = op == 1 ? BinaryPrimitives.ReadUInt16LittleEndian(layout[4..]) : 0,
                ColumnSpacing = op == 2 ? BinaryPrimitives.ReadUInt16LittleEndian(layout[4..]) : 0,
                Padding = new Thickness(BinaryPrimitives.ReadUInt16LittleEndian(layout[6..])),
            },
            1 or 2 => new StackPanel {
                Orientation = op == 1 ? Orientation.Vertical : Orientation.Horizontal,
                Spacing = BinaryPrimitives.ReadUInt16LittleEndian(layout[4..]),
                Padding = new Thickness(BinaryPrimitives.ReadUInt16LittleEndian(layout[6..])),
            },
            21 => new Grid(),
            16 => new ToggleSwitch { Tag = id, OnContent = null, OffContent = null },
            17 => new Slider {
                Tag = id, StepFrequency = 1,
                Maximum = BinaryPrimitives.ReadUInt16LittleEndian(layout[4..]),
                Minimum = BinaryPrimitives.ReadUInt16LittleEndian(layout[6..]),
            },
            18 => new ProgressBar { Maximum = BinaryPrimitives.ReadUInt16LittleEndian(layout[4..]) },
            23 => ActionButton(id, (layout[4] & 1) != 0, true),
            14 => ActionButton(id, (layout[4] & 1) != 0),
            12 => Viewport(id, BinaryPrimitives.ReadUInt16LittleEndian(layout[4..])),
            10 => new Grid { Padding = new Thickness(BinaryPrimitives.ReadUInt16LittleEndian(layout[6..])) },
            3 => new TextBlock { FontSize = 17, TextAlignment = TextAlignment.Center, TextWrapping = TextWrapping.Wrap },
            4 => new Button { Tag = id },
            20 => new TextBox { Tag = id, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, VerticalContentAlignment = VerticalAlignment.Top },
            9 => new TextBox { Tag = id, VerticalContentAlignment = VerticalAlignment.Center },
            _ => throw new InvalidDataException()
        };
        var width = BinaryPrimitives.ReadUInt16LittleEndian(layout);
        var height = BinaryPrimitives.ReadUInt16LittleEndian(layout[2..]);
        var fillWidth = (placement & 256) != 0;
        var fillHeight = (placement & 512) != 0;
        if (control is TextBlock label && (height > 0 || weight > 0 || fillHeight))
        {
            var frame = new Grid();
            label.VerticalAlignment = VerticalAlignment.Center;
            frame.Children.Add(label);
            framedLabels.Add(id, label);
            control = frame;
        }
        if (!fillWidth && (op == 12 || (placement & 16) != 0)) control.Width = width;
        if (!fillHeight && (op == 12 || (placement & 32) != 0)) control.Height = height;
        if ((placement & 128) != 0) weighted.Add(id, op == 1 ? Orientation.Vertical : Orientation.Horizontal);
        placement &= 15;
        if (width > 0) control.MinWidth = width;
        if (height > 0) control.MinHeight = height;
        // Alignment codes 1..9 run from top-start to bottom-end, row first.
        control.HorizontalAlignment = fillWidth ? HorizontalAlignment.Stretch : placement switch {
            1 or 4 or 7 or 10 => HorizontalAlignment.Left,
            3 or 6 or 9 => HorizontalAlignment.Right,
            _ => HorizontalAlignment.Center,
        };
        control.VerticalAlignment = fillHeight ? VerticalAlignment.Stretch : placement switch {
            >= 1 and <= 3 or 10 => VerticalAlignment.Top,
            >= 7 and <= 9 => VerticalAlignment.Bottom,
            _ => VerticalAlignment.Center,
        };
        AutomationProperties.SetAutomationId(control, $"rnkit-{id}");
        if (control is ToggleSwitch toggle) toggle.Toggled += Toggled;
        if (control is Slider slider) slider.ValueChanged += Moved;
        if (control is Button button) button.Click += OnClick;
        if (control is TextBox field)
        {
            field.TextCompositionStarted += Started;
            field.TextCompositionEnded += Ended;
            field.TextChanged += Changed;
        }
        controls.Add(id, control);
        if (op == 21)
        {
            destinations.Add(id, ((layout[4] & 4) != 0, ""));
            return;
        }
        if (parent != 0 && controls[parent] is Button action && actions.ContainsKey(action))
        {
            control.IsHitTestVisible = false;
            action.Content = control;
            contentParents.Add(id, action);
            return;
        }
        if (parent != 0 && controls[parent] is ScrollViewer scroll)
        {
            scroll.Content = control;
            contentParents.Add(id, scroll);
            return;
        }
        var panel = parent == 0 ? (Panel)Root : (Panel)controls[parent];
        if (alignments.TryGetValue(parent, out var cross))
        {
            var orientation = controls[parent] is StackPanel stack ? stack.Orientation : weighted[parent];
            if (orientation == Orientation.Vertical && !fillWidth)
                control.HorizontalAlignment = cross == 1 ? HorizontalAlignment.Left : HorizontalAlignment.Right;
            else if (orientation == Orientation.Horizontal && !fillHeight)
                control.VerticalAlignment = cross == 1 ? VerticalAlignment.Top : VerticalAlignment.Bottom;
        }
        if (weighted.TryGetValue(parent, out var axis))
        {
            var tracks = (Grid)panel;
            var length = weight > 0 ? new GridLength(weight, GridUnitType.Star) : GridLength.Auto;
            if (axis == Orientation.Vertical)
            {
                Grid.SetRow(control, tracks.RowDefinitions.Count);
                tracks.RowDefinitions.Add(new RowDefinition { Height = length });
                if (weight > 0) control.VerticalAlignment = VerticalAlignment.Stretch;
            }
            else
            {
                Grid.SetColumn(control, tracks.ColumnDefinitions.Count);
                tracks.ColumnDefinitions.Add(new ColumnDefinition { Width = length });
                if (weight > 0) control.HorizontalAlignment = HorizontalAlignment.Stretch;
            }
        }
        panel.Children.Add(control);
        if (!fillWidth && placement == 10 && control.FlowDirection == FlowDirection.RightToLeft)
            control.HorizontalAlignment = HorizontalAlignment.Right;
    }

    void OnClick(object sender, RoutedEventArgs args) => pressed((ulong)((Button)sender).Tag);

    public void Dispose()
    {
        foreach (var toggle in controls.Values.OfType<ToggleSwitch>()) toggle.Toggled -= Toggled;
        foreach (var slider in controls.Values.OfType<Slider>()) slider.ValueChanged -= Moved;
        foreach (var button in controls.Values.OfType<Button>()) DisconnectButton(button);
        foreach (var box in controls.Values.OfType<TextBox>()) Disconnect(box);
        foreach (var view in controls.Values.OfType<ScrollViewer>()) view.ViewChanged -= Scrolled;
        if (dialog != null)
        {
            Root.Loaded -= RootLoaded;
            dialog.Closing -= Closing;
            dialog.Closed -= Closed;
            pages.Clear();
            destinations.Clear();
            if (dialogShown) dialog.Hide();
            dialog.Content = null;
            dialog = null;
        }
        contentParents.Clear();
        Root.Children.Clear();
        weighted.Clear();
        alignments.Clear();
        framedLabels.Clear();
        controls.Clear();
    }
}
