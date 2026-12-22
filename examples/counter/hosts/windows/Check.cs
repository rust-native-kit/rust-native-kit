using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;

internal static class Check
{
    private static void Require(bool value, string message)
    {
        if (!value) throw new InvalidOperationException(message);
    }

    private static async Task WaitFor(Func<bool> condition, string message)
    {
        for (int attempt = 0; attempt < 100; attempt++)
        {
            if (condition()) return;
            await Task.Delay(25);
        }
        throw new TimeoutException(message);
    }

    // Opt-in capture of the app content only, even when other windows overlap it.
    private static async Task Capture(Grid root, string path)
    {
        var image = new Microsoft.UI.Xaml.Media.Imaging.RenderTargetBitmap();
        await image.RenderAsync(root);
        var pixels = await image.GetPixelsAsync();
        var bytes = new byte[pixels.Length];
        using (var reader = Windows.Storage.Streams.DataReader.FromBuffer(pixels))
            reader.ReadBytes(bytes);
        using var file = File.Create(path);
        using var stream = file.AsRandomAccessStream();
        var png = await Windows.Graphics.Imaging.BitmapEncoder.CreateAsync(
            Windows.Graphics.Imaging.BitmapEncoder.PngEncoderId, stream);
        png.SetPixelData(Windows.Graphics.Imaging.BitmapPixelFormat.Bgra8,
            Windows.Graphics.Imaging.BitmapAlphaMode.Premultiplied,
            (uint)image.PixelWidth, (uint)image.PixelHeight, 96, 96, bytes);
        await png.FlushAsync();
    }

    // A frame can carry the size or the border of a control. Look inside it.
    static T Inner<T>(object? view) where T : class =>
        view as T ?? Inner<T>(((Grid)view!).Children.Single());

    public static async Task Photos(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        var column=(StackPanel)root.Children.Single();
        var list=(RustNativeKit.RnkitList)column.Children[0];
        var buttons=(StackPanel)column.Children[1];
        Image? Photo(int i) => ((list.Rows.TryGetElement(i) as Grid)?.Children.FirstOrDefault() as StackPanel)?.Children[0] as Image;
        void Press(int i)
        {
            var peer=new ButtonAutomationPeer((Button)buttons.Children[i]);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        await WaitFor(()=>Photo(1)!=null,"Missing photo controls");
        var original=Photo(0);
        Press(0);
        await WaitFor(()=>Photo(0)?.Source!=null && Photo(1)?.Source!=null &&
            !ReferenceEquals(Photo(0)?.Source,Photo(1)?.Source),"Image decode and swap");
        Require(ReferenceEquals(original,Photo(0)),"Superseded image control");
        await WaitFor(()=>Photo(3)?.Source!=null,"Other thumbnails");
        var starts = RustNativeKit.RnkitImage.Decodes;
        Press(0);
        await WaitFor(()=>Photo(0)?.Source!=null && ReferenceEquals(Photo(0)?.Source,Photo(1)?.Source),"Decoded cache");
        Require(starts==RustNativeKit.RnkitImage.Decodes,"Redundant decode");
        Console.WriteLine($"100000 photos, {list.Binds} initial bindings, extent {list.Scroll.ExtentHeight}");
        Require(list.Binds<50 && list.Scroll.ExtentHeight==8400000, "Virtualization");
        Press(1);
        await WaitFor(()=>Photo(50000)!=null, "Mid");
        Press(2);
        await WaitFor(()=>Photo(99999)?.Source!=null, "End");
        Press(3);
        await WaitFor(()=>Photo(0)?.Source!=null && Photo(3)?.Source!=null,"Back");
        Require(ReferenceEquals(Photo(0)?.Source,Photo(1)?.Source),"Shared image");
        await Task.Delay(120);
        if (Environment.GetEnvironmentVariable("RNKIT_CAPTURE") is string path)
            await Capture(root,path);
    }

    public static async Task Shares(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var column = (StackPanel)root.Children.Single();
        FrameworkElement Item(int row, int i) => (FrameworkElement)((Grid)column.Children[row]).Children[i];
        double X(int i) => Item(0,i).TransformToVisual(column).TransformPoint(default).X;
        Require(Math.Abs(Math.Abs(X(2)-X(0))-212) < 1, "Spacer width");
        Require(Math.Abs(Item(1,0).ActualWidth-86)<1 && Math.Abs(Item(1,1).ActualWidth-172)<1, "Column weights");
        Require(Math.Abs(Item(2,0).ActualHeight-48)<1 && Math.Abs(Item(2,1).ActualHeight-96)<1, "Row weights");
    }

    public static async Task Dialogs(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var column = (StackPanel)root.Children.Single();
        var label = (TextBlock)((Grid)column.Children[0]).Children[0];
        var count = (TextBlock)column.Children[2];
        var actions = (StackPanel)column.Children[1];
        static void Activate(Button button)
        {
            var peer = new ButtonAutomationPeer(button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        // The popup contains the template's visual root, not necessarily
        // the ContentDialog object. Inspect what the user can actually see.
        static IEnumerable<FrameworkElement> Tree(DependencyObject node)
        {
            if (node is FrameworkElement element) yield return element;
            for (int i=0; i<Microsoft.UI.Xaml.Media.VisualTreeHelper.GetChildrenCount(node); i++)
            {
                var child = Microsoft.UI.Xaml.Media.VisualTreeHelper.GetChild(node,i);
                foreach (var e in Tree(child)) yield return e;
            }
        }
        IEnumerable<FrameworkElement> Visible()
        {
            // ContentDialog may host focus under a separate popup root.
            var focused = FocusManager.GetFocusedElement(root.XamlRoot) as DependencyObject;
            if (focused!=null)
            {
                while (Microsoft.UI.Xaml.Media.VisualTreeHelper.GetParent(focused) is DependencyObject parent)
                    focused = parent;
                foreach (var e in Tree(focused)) yield return e;
            }
            foreach (var p in Microsoft.UI.Xaml.Media.VisualTreeHelper.GetOpenPopupsForXamlRoot(root.XamlRoot))
                if (p.Child != null) foreach (var e in Tree(p.Child)) yield return e;
        }
        StackPanel? Current() => Visible().OfType<StackPanel>().FirstOrDefault(p=>
            p.Children.Count == 3 && p.Children[0] is TextBlock text && text.Text=="표지 색을 골라 주세요");
        for (var i=0;i<2;i++)
        {
            var opener = (Button)actions.Children[i];
            await WaitFor(()=>opener.IsLoaded && opener.ActualWidth>0 &&
                opener.Focus(FocusState.Keyboard) && opener.FocusState != FocusState.Unfocused, "Opener not ready");
            Activate(opener);
            await WaitFor(()=>Current()?.ActualWidth>0, "ContentDialog did not show the picker");
            Require(Visible().OfType<TextBlock>().Any(t=>t.Text=="표지 선택"),"Dialog title");
            var choice=Current()!;
            if (i==0) Activate((Button)((StackPanel)choice.Children[1]).Children[1]);
            else Activate((Button)choice.Children[2]);
            await WaitFor(()=>count.Text=="닫은 횟수 "+(i+1),"one close");
            await WaitFor(()=>Current()==null &&
                Microsoft.UI.Xaml.Media.VisualTreeHelper.GetOpenPopupsForXamlRoot(root.XamlRoot).Count==0 &&
                FocusManager.GetFocusedElement(root.XamlRoot) is Button,"Open popup after dismissal");
            Require(label.Text=="표지 · 민트","Selection preserved");
        }
    }

    private static async Task Pixel(FrameworkElement pad, int x, int y, byte r, byte g, byte b)
    {
        pad.UpdateLayout();
        var image = new Microsoft.UI.Xaml.Media.Imaging.RenderTargetBitmap();
        await image.RenderAsync(pad);
        var data = await image.GetPixelsAsync();
        var bytes = new byte[data.Length];
        using var reader=Windows.Storage.Streams.DataReader.FromBuffer(data);
        reader.ReadBytes(bytes);
        int pos=((int)(y*image.PixelHeight/pad.ActualHeight)*image.PixelWidth+(int)(x*image.PixelWidth/pad.ActualWidth))*4;
        Require(Math.Abs(bytes[pos+2]-r)<10 && Math.Abs(bytes[pos+1]-g)<10 && Math.Abs(bytes[pos]-b)<10,
            $"Surface ({x},{y}) was {bytes[pos+2]},{bytes[pos+1]},{bytes[pos]}");
    }

    public static async Task Ink(Grid root, Window? touchWindow)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var column = (StackPanel)root.Children.Single();
        var header = (Grid)column.Children[0];
        var pad = (Grid)column.Children[1];
        var actions = (StackPanel)column.Children[2];
        var canvas=(Canvas)((Viewbox)pad.Children.Single()).Child;
        Require(AutomationProperties.GetName(pad)=="밤하늘 엽서", "Accessible canvas name");
        Require(Math.Abs(pad.ActualWidth-264)<0.1 && Math.Abs(pad.ActualHeight-174)<0.1,"Canvas dimensions");
        int before = canvas.Children.Count;
        Require(before >= 12, "Missing vector paths");
        var moon = canvas.Children[0];
        static void Press(Button button) =>
            ((IInvokeProvider)new ButtonAutomationPeer(button).GetPattern(PatternInterface.Invoke)).Invoke();
        await Pixel(pad,200,42,252,210,135);
        await Pixel(pad,125,48,26,40,79);
        var add = header.Children.OfType<Button>().Single();
        Press(add);
        await WaitFor(()=>canvas.Children.Count==before+1,"Append shape");
        Require(ReferenceEquals(moon,canvas.Children[0]),"Rebuilt unchanged background");
        await Pixel(pad,125,48,255,246,214);
        Press((Button)actions.Children[0]);
        await WaitFor(()=>canvas.Children.Count==before,"Undo shape");
        Require(ReferenceEquals(moon,canvas.Children[0]),"Lost retained geometry after undo");
        await Pixel(pad,125,48,26,40,79);
        if (touchWindow != null)
        {
            await TouchCheck.Trace(touchWindow, pad, 1, (_, t) => (32 + 196 * t, 94 + 11 * Math.Sin(6 * t)));
            await WaitFor(() => canvas.Children.Count > before, "Touch stroke never started");
            Require(ReferenceEquals(moon,canvas.Children[0]), "Stroke invalidated the background");
            Press((Button)actions.Children[0]);
            await WaitFor(() => canvas.Children.Count == before, "Touch stroke did not undo as a unit");
            Console.WriteLine("WinUI native touch stroke and undo");
        }
        if(Environment.GetEnvironmentVariable("RNKIT_INK_CAPTURE") is string path) await Capture(root,path);
    }

    public static async Task Orbit(Grid root, Window? touchWindow)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var column=(StackPanel)root.Children.Single();
        var surface=(StackPanel)column.Children[1];
        var title=(TextBlock)column.Children[0];
        Require(surface.ActualWidth==264 && surface.ActualHeight==170,"Gesture hit area");
        Require(surface.ManipulationMode==ManipulationModes.None,"Gesture capture");
        void Press(int index) {
            var controls=(StackPanel)column.Children[3];
            var peer = new ButtonAutomationPeer((Button)controls.Children[index]);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        Press(0); await WaitFor(()=>title.Text=="색 변경","Keyboard color");
        Press(1); await WaitFor(()=>title.Text=="빛 전환","Keyboard light");
        Press(2); await WaitFor(()=>title.Text=="별을 움직여 보세요","Keyboard reset");
        if (touchWindow != null)
        {
            var metrics = (TextBlock)column.Children[2];
            await TouchCheck.Trace(touchWindow, surface, 1, (_, t) => (132 + 60 * t, 85 + 25 * t));
            await WaitFor(() => title.Text == "별 이동", "Native drag");
            Press(2); await WaitFor(() => title.Text == "별을 움직여 보세요", "Drag reset");
            await TouchCheck.Trace(touchWindow, surface, 2, (i, t) => {
                double length = (i == 0 ? -1 : 1) * (40 + 20 * t);
                return (132 + length * Math.Cos(t * Math.PI / 2), 85 + length * Math.Sin(t * Math.PI / 2));
            });
            Console.WriteLine("WinUI native two-finger scale and rotation " + metrics.Text);
            await WaitFor(() => metrics.Text.StartsWith("150%") && metrics.Text.EndsWith("90°"),
                "Unexpected two-finger transform " + metrics.Text);
        }
    }

    public static async Task Chapters(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var shell=Inner<StackPanel>(root.Children.Single());
        var menu=Inner<StackPanel>(shell.Children[0]);
        var deck=(Panel)shell.Children[1];
        UIElement Shown()=> deck.Children.Single(p=>p.Visibility==Visibility.Visible);
        StackPanel Page()=> Inner<StackPanel>(((Panel)Shown()).Children.Single());
        async Task Click(StackPanel panel,int slot){
            var old=Shown();
            var peer=new ButtonAutomationPeer(Inner<Button>(panel.Children[slot]));
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
            await WaitFor(()=>old.Visibility==Visibility.Collapsed || !deck.Children.Contains(old),"Previous page remained");
            Require(!ReferenceEquals(Shown(),old),"Page did not change");
        }
        var diary=Shown();
        await Click(Page(),1);
        var editor=Shown();
        var field=Inner<TextBox>(Page().Children[1]);
        field.Text="Mira";
        await WaitFor(()=>((Button)(Inner<StackPanel>(Page().Children[2])).Children[1]).IsEnabled,"Edit not bound");
        await Click(menu,1);
        var chat=Shown();
        await Click(Page(),1);
        var talking=Shown();
        await Click(menu,2);
        await Click(menu,0);
        Require(ReferenceEquals(editor,Shown()) && field.Text=="Mira","Editor state lost");
        await Click(Inner<StackPanel>(Page().Children[2]),1);
        Require(ReferenceEquals(diary,Shown()),"Missing retained diary");
        await Click(menu,1);
        Require(ReferenceEquals(talking,Shown()),"Missing retained conversation");
        await Click(Page(),1);
        Require(ReferenceEquals(chat,Shown()),"Missing retained chat");
        Require(deck.Children.Count==3,"Detail controls leaked");
    }

    public static async Task Tints(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var column=(StackPanel)root.Children.Single();
        var label=(TextBlock)column.Children[0];
        var save=(Button)((StackPanel)column.Children[1]).Children[0];
        var options=(StackPanel)column.Children[2];
        var toggle=(Button)options.Children[1];
        void Tap(Button button) =>
            ((IInvokeProvider)new ButtonAutomationPeer(button).GetPattern(PatternInterface.Invoke)).Invoke();
        byte Red()=>((Microsoft.UI.Xaml.Media.SolidColorBrush)save.Background).Color.R;
        Require(save.ActualWidth==230 && save.ActualHeight==52,"Styled button bounds");
        Require(save.Content.ToString()=="기록 남기기" && Red()==47,"Initial style");
        Require(save.Focus(FocusState.Keyboard),"Failed to focus native button");
        await WaitFor(()=>((Microsoft.UI.Xaml.Media.SolidColorBrush)save.Foreground).Color.R==252,"Keyboard focus");
        Tap(save);
        await WaitFor(()=>label.Text=="기록 1개","Press");
        Tap(toggle);
        await WaitFor(()=>!save.IsEnabled && Red()==219,"Disable style");
        await RequireButtonFill(save);
        Tap((Button)options.Children[0]);
        Tap(toggle);
        await WaitFor(()=>save.IsEnabled && Red()==15,"Restore color");
        Require(save.ActualWidth==230 && save.ActualHeight==52,"Appearance should not resize");
    }

    public static async Task Adaptive(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var title=(TextBlock)panel.Children[0];
        var status=(TextBlock)panel.Children[2];
        var save=(Button)panel.Children[1];
        var controls=(StackPanel)panel.Children[3];
        void Tap(Button b) => ((IInvokeProvider)new ButtonAutomationPeer(b).GetPattern(PatternInterface.Invoke)).Invoke();
        var original=root.RequestedTheme;
        try {
            root.RequestedTheme=ElementTheme.Light;
            await WaitFor(()=>status.Text=="라이트 모드","Light mode");
            Tap(save);
            await WaitFor(()=>save.Content.ToString()=="기록 1개","Action");
            root.RequestedTheme=ElementTheme.Dark;
            await WaitFor(()=>status.Text=="다크 모드","Dark mode");
            Tap((Button)controls.Children[0]);
            await WaitFor(()=>status.Text=="라이트 모드","Local preview");
            Tap((Button)controls.Children[1]);
            await WaitFor(()=>status.Text=="다크 모드","Back to system");
            root.Width=340; root.Height=480;
            await WaitFor(()=>title.Text=="세로 · 좁게","Compact");
            root.Width=860; root.Height=400;
            await WaitFor(()=>title.Text=="가로 · 넓게","Expanded");
            Require(save.Content.ToString()=="기록 1개","Lost local state");
        } finally {
            root.RequestedTheme=original;
            root.ClearValue(FrameworkElement.WidthProperty);
            root.ClearValue(FrameworkElement.HeightProperty);
        }
    }

    public static async Task Regions(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var note=(StackPanel)panel.Children[1];
        var card=(StackPanel)panel.Children[2];
        var tools=(StackPanel)panel.Children[3];
        var edit=(Button)tools.Children[0];
        Button Like() => (Button)card.Children.Single();
        void Tap(Button b) => ((IInvokeProvider)new ButtonAutomationPeer(b).GetPattern(PatternInterface.Invoke)).Invoke();
        var old=Like();
        Tap(old);
        await WaitFor(()=>Like().Content.ToString()=="아침 · 공감 1","Click");
        Tap(edit);
        await WaitFor(()=>note.Children.Single() is TextBox,"Input");
        var input=(TextBox)note.Children.Single();
        Tap((Button)tools.Children[1]);
        await WaitFor(()=>input.Text=="봄날의 산책","Fill");
        Tap((Button)tools.Children[2]);
        await WaitFor(()=>Like().Content.ToString()=="저녁 · 공감 0","Card replacement");
        Require(ReferenceEquals(input,note.Children.Single()),"Field was replaced");
        Require(!ReferenceEquals(old,Like()),"Old button survived its key");
        Tap(edit);
        await WaitFor(()=>note.Children.Single() is TextBlock label && label.Text=="봄날의 산책","Preview");
        Require(ReferenceEquals(edit,tools.Children[0]),"Unexpected rebuild");
    }

    public static async Task Motion(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var card=(Button)panel.Children[1];
        var tools=(StackPanel)panel.Children[2];
        var transform=(Microsoft.UI.Xaml.Media.CompositeTransform)card.RenderTransform;
        void Tap(int i) => ((IInvokeProvider)new ButtonAutomationPeer((Button)tools.Children[i]).GetPattern(PatternInterface.Invoke)).Invoke();
        Require(transform.TranslateX==-34,"Initial position");
        Tap(0);
        await WaitFor(()=>Math.Abs(transform.TranslateX-34)<0.1 && Math.Abs(card.Opacity-0.62)<0.01,"Forward");
        Require(Math.Abs(transform.Rotation-9)<0.1 && Math.Abs(transform.ScaleX-0.88)<0.01,"Independent channels");
        Tap(1);
        await WaitFor(()=>Math.Abs(transform.TranslateX+34)<0.1,"Reverse");
        Tap(0);
        await Task.Delay(120);
        Tap(2);
        await WaitFor(()=>Math.Abs(transform.TranslateX+34)<0.1 && card.Opacity==1,"Override");
        await Task.Delay(700);
        Require(transform.TranslateX==-34 && transform.ScaleX==1 && transform.Rotation==0,"Retired animation");
    }

    public static async Task Dock(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var rail=(StackPanel)panel.Children[1];
        var chip=(FrameworkElement)rail.Children.Single();
        var tools=(StackPanel)panel.Children[2];
        var status=(TextBlock)panel.Children[0];
        var transform=(Microsoft.UI.Xaml.Media.CompositeTransform)chip.RenderTransform;
        void Tap(int i) => ((IInvokeProvider)new ButtonAutomationPeer((Button)tools.Children[i]).GetPattern(PatternInterface.Invoke)).Invoke();
        Require(transform.TranslateX==-74,"Initial offset");
        Tap(0);
        await WaitFor(()=>status.Text=="오른쪽으로","Started");
        await Task.Delay(72);
        Require(Math.Abs(transform.TranslateX+74)<0.5,"Hold before delay "+transform.TranslateX);
        await Task.Delay(640);
        Tap(1);
        await WaitFor(()=>status.Text.StartsWith("멈춤 ·"),"Stopped");
        var sample=double.Parse(status.Text.Split(' ').Last());
        double stopped=transform.TranslateX;
        Console.WriteLine($"WinUI stopped {stopped} sample {sample}");
        Require(Math.Abs(sample)<65 && Math.Abs(sample-stopped)<1,"Presentation");
        await Task.Delay(250);
        Require(Math.Abs(stopped-transform.TranslateX)<0.1,"No stale animation");
        Tap(2);
        await WaitFor(()=>Math.Abs(transform.TranslateX+74)<0.1,"Reset");
    }

    public static async Task Reveal(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var bar=(StackPanel)panel.Children[1];
        var icons=(StackPanel)panel.Children[2];
        var label=(TextBlock)panel.Children[0];
        void Tap(int row,int i) => ((IInvokeProvider)new ButtonAutomationPeer((Button)((StackPanel)panel.Children[row]).Children[i]).GetPattern(PatternInterface.Invoke)).Invoke();
        Require(Math.Abs(bar.Opacity-0.28)<0.01 && Math.Abs(icons.Opacity-0.16)<0.01,"Initial frame");
        Tap(3,0);
        await WaitFor(()=>bar.Opacity>0.45,"Bar in motion");
        Tap(3,1);
        await WaitFor(()=>label.Text=="일시정지","Pause");
        double at=bar.Opacity;
        await Task.Delay(210);
        Require(at<0.96 && Math.Abs(at-bar.Opacity)<0.01 && Math.Abs(icons.Opacity-0.16)<0.01,"Paused first stage");
        Tap(3,2);
        await WaitFor(()=>label.Text=="완료 1" && icons.Opacity>0.98,"Resume");
        Tap(4,0);
        await WaitFor(()=>Math.Abs(bar.Opacity-0.892)<0.01 && Math.Abs(icons.Opacity-0.16)<0.01,"Seek");
        Tap(4,1);
        await WaitFor(()=>label.Text=="완료 2" && Math.Abs(bar.Opacity-0.28)<0.01,"Reverse");
        Tap(3,0);
        await WaitFor(()=>bar.Opacity>0.4,"Replay");
        Tap(4,2);
        await WaitFor(()=>label.Text=="취소됨","Cancel");
        await Task.Delay(1500);
        Require(label.Text=="취소됨" && bar.Opacity<0.97,"Late callbacks retired");
    }

    public static async Task Focus(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel = (StackPanel)root.Children.Single();
        var actions = (StackPanel)panel.Children[0];
        var title = (TextBox)panel.Children[1];
        var note = (TextBox)panel.Children[2];
        void Tap(int i) => ((IInvokeProvider)new ButtonAutomationPeer((Button)actions.Children[i]).GetPattern(PatternInterface.Invoke)).Invoke();
        Tap(0);
        await WaitFor(() => title.FocusState != FocusState.Unfocused, "Focus heading");
        Tap(1);
        await WaitFor(() => note.FocusState != FocusState.Unfocused && note.SelectionLength > 0, "Focus body");
        Require(note.SelectedText == "오늘의 기록🙂" && note.SelectionStart == 0, "Select new text");
        note.SelectedText = "def";
        await WaitFor(() => ((TextBlock)panel.Children[3]).Text == "제목 0자 · 본문 3자", "Selection edit");
        Tap(2);
        await WaitFor(() => note.FocusState == FocusState.Unfocused && title.FocusState == FocusState.Unfocused, "Blur only active editor");
    }

    public static async Task Profile(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=Inner<StackPanel>(root.Children.Single());
        var line=(Grid)panel.Children[1];
        var label=Inner<TextBlock>(line.Children[1]);
        var button=Inner<Button>(line.Children[2]);
        var actions=(Grid)panel.Children[2];
        var expand=Inner<Button>(actions.Children[0]);
        void Tap(Button b) => ((IInvokeProvider)new ButtonAutomationPeer(b).GetPattern(PatternInterface.Invoke)).Invoke();
        double X() => button.TransformToVisual(root).TransformPoint(new Windows.Foundation.Point(0,0)).X;
        await WaitFor(()=>label.ActualHeight>0 && label.IsTextTrimmed,"Truncation");
        var first=label.ActualHeight;
        var edge=X();
        // A trimmed TextBlock reports its glyph extent in ActualWidth.
        // Compare the native layout slot and rendered box with the other hosts.
        var assigned = line.ColumnDefinitions[1].ActualWidth;
        Console.WriteLine($"Profile column {assigned:F1}, render {label.RenderSize.Width:F1}, text {label.ActualWidth:F1}, action {button.ActualWidth:F1}");
        Require(label.Text=="시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리" && label.FontSize==16, "Profile text");
        Require(Math.Abs(assigned-144)<1 && Math.Abs(label.RenderSize.Width-assigned)<1 && label.ActualWidth<=assigned+1 && Math.Abs(button.ActualWidth-64)<1,"Profile sizing");
        Tap(expand);
        await WaitFor(()=>label.ActualHeight>first*1.5 && label.MaxLines==2,"Wrapping");
        Require(label.FontWeight.Weight==700 && Math.Abs(X()-edge)<1 && label.FontSize==20, "Font and action edge");
        Tap(button);
        await WaitFor(()=>(Inner<TextBlock>(actions.Children[1])).Text=="열기 1회","Retained action");
        Tap(expand);
        await WaitFor(()=>Math.Abs(label.ActualHeight-first)<1,"Restored size");
    }

    public static async Task Covers(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var stack=(StackPanel)root.Children.Single();
        var action=(Button)stack.Children[0];
        var pad=(StackPanel)action.Content;
        var state=(TextBlock)stack.Children[1];
        Require(pad.ActualWidth==252 && pad.ActualHeight==112 && pad.CornerRadius.TopLeft==20,"Card box");
        Require(pad.BorderThickness.Top==2 && pad.Padding.Top==16 && pad.Shadow!=null,"Card edge");
        Require(pad.Background is Microsoft.UI.Xaml.Media.LinearGradientBrush, "Card gradient");
        void Toggle() => ((IInvokeProvider)new ButtonAutomationPeer(action).GetPattern(PatternInterface.Invoke)).Invoke();
        await Pixel(pad,20,56,47,82,204);
        await Pixel(pad,232,56,124,56,171);
        Toggle();
        await WaitFor(()=>state.Text=="초록 표지","Solid");
        await Pixel(pad,20,56,18,119,101);
        Require(pad.Shadow==null && pad.Padding.Top==16 && pad.ActualWidth==252,"Geometry after paint");
        Toggle();
        await WaitFor(()=>state.Text=="보라 표지","Gradient restored");
        await Pixel(pad,232,56,124,56,171);
    }

    public static async Task Swatches(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var line=(Grid)panel.Children[1];
        var layer=(Grid)panel.Children[2];
        var sea=(Button)line.Children[0];
        var forest=(Button)line.Children[2];
        var sunset=(Button)line.Children[4];
        var save=(Button)layer.Children[1];
        Windows.Foundation.Point Origin(FrameworkElement e) => e.TransformToVisual(panel).TransformPoint(new Windows.Foundation.Point(0,0));
        void Near(double x,double expected)=>Require(Math.Abs(x-expected)<1, $"Coordinate {x} expected {expected}");
        Near(panel.Padding.Left,14);
        Near(panel.Padding.Right,22);
        Near(Origin(line).X,16);
        Near(Origin(sea).X,22);
        Near(Origin(forest).X,98);
        Near(Origin(sunset).X,174);
        Near(Origin(save).X,162);
        Near(Origin(sea).Y+sea.ActualHeight,Origin(forest).Y+forest.ActualHeight);
        Near(Origin(save).Y-Origin(sea).Y-sea.ActualHeight,23);
        void Tap(Button b) => ((IInvokeProvider)new ButtonAutomationPeer(b).GetPattern(PatternInterface.Invoke)).Invoke();
        Tap(forest);Tap(save);
        await WaitFor(()=>((TextBlock)layer.Children[0]).Text=="숲 저장됨","Swatch saved");
    }

    public static async Task Spacing(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var title=(TextBlock)panel.Children[0];
        var field=(TextBox)panel.Children[1];
        var row=(Grid)panel.Children[2];
        var tight=(Button)row.Children[0];
        var roomy=(Button)row.Children[1];
        void Verify(bool expanded) {
            root.UpdateLayout();
            Require(title.FontSize==(expanded?24:16),"Font size");
            Require(row.Padding.Left==(expanded?12:0),"Insets");
            Require(row.ColumnSpacing==(expanded?16:0),"Spacing");
            Require(Math.Abs(roomy.ActualWidth-(expanded?104:124))<1.5,"Weighted width");
            Require(field.Text=="산책을 마치고","Kept input");
        }
        void Tap(Button b)=>((IInvokeProvider)new ButtonAutomationPeer(b).GetPattern(PatternInterface.Invoke)).Invoke();
        Verify(false);
        Tap(roomy);
        await WaitFor(()=>panel.Spacing==18,"Roomy");
        Verify(true);
        Tap(tight);
        await WaitFor(()=>panel.Spacing==10,"Compact");
        Verify(false);
    }

    public static async Task Work(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var label=(TextBlock)panel.Children[2];
        var actions=(StackPanel)panel.Children[3];
        void Tap(int n)=>((IInvokeProvider)new ButtonAutomationPeer((Button)actions.Children[n]).GetPattern(PatternInterface.Invoke)).Invoke();
        await WaitFor(()=>label.Text=="바다 · #A0B1CC","Preview on appear: "+label.Text);
        Tap(1);
        await WaitFor(()=>label.Text=="노을 · #D69D75","Sunset worker: "+label.Text);
        Tap(0);
        await WaitFor(()=>label.Text=="바다 · #A0B1CC","Sea worker: "+label.Text);
    }

    public static async Task Reading(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var title=(TextBlock)panel.Children[0];
        var input=(TextBox)panel.Children[1];
        var action=(Button)panel.Children[2];
        Require(AutomationProperties.GetHeadingLevel(title)==AutomationHeadingLevel.Level1,"Heading");
        Require(AutomationProperties.GetName(input)=="책 제목"&&input.Text=="여름의 책","Input");
        var provider=(IInvokeProvider)new ButtonAutomationPeer(action).GetPattern(PatternInterface.Invoke);
        void CheckAction(bool saved) {
            Require(AutomationProperties.GetAutomationId(action)=="book-action","Book ID");
            Require(AutomationProperties.GetName(action)==(saved?"여름의 책 삭제":"여름의 책 저장"),"Accessible name");
            Require(AutomationProperties.GetHelpText(action)==(saved?"읽기 목록에서 뺍니다":"읽기 목록에 추가합니다"),"Accessible help");
        }
        CheckAction(false);
        provider.Invoke();
        await WaitFor(()=>action.Content?.ToString()=="삭제","Save book");
        CheckAction(true);
        provider.Invoke();
        await WaitFor(()=>action.Content?.ToString()=="저장","Remove book");
        CheckAction(false);
    }

    public static async Task Lookup(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        root.UpdateLayout();
        var panel=(StackPanel)root.Children.Single();
        var title=(TextBlock)panel.Children[3];
        var saved=(TextBlock)panel.Children[5];
        var buttons=(StackPanel)panel.Children[2];
        var add=(Button)panel.Children[4];
        void Tap(Button button)=>((IInvokeProvider)new ButtonAutomationPeer(button).GetPattern(PatternInterface.Invoke)).Invoke();
        await WaitFor(()=>title.Text=="봄을 기다리며","Initial request");
        Tap((Button)buttons.Children[1]);
        Tap((Button)buttons.Children[2]);
        await WaitFor(()=>title.Text=="가을의 문장"&&add.IsEnabled,"Latest result");
        Tap(add);
        await WaitFor(()=>saved.Text=="가을의 문장 · 1회","Single save");
        await Task.Delay(470);
        Require(title.Text=="가을의 문장","Old request should stay cancelled");
    }

    public static async Task Notes(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        var stack = Inner<StackPanel>(root.Children.Single());
        var area = Inner<TextBox>(stack.Children[0]);
        var status = Inner<TextBlock>(stack.Children[1]);
        var buttons = Inner<StackPanel>(stack.Children[2]);
        void Tap(int index)
        {
            var peer = new ButtonAutomationPeer(Inner<Button>(buttons.Children[index]));
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        Require(area.AcceptsReturn && area.TextWrapping == TextWrapping.Wrap, "Text settings");
        area.Text = "one\r\ntwo";
        await WaitFor(() => status.Text == "2줄 · 7자", "Newline normalization");
        Tap(0);
        await WaitFor(() => area.Text.ReplaceLineEndings("\n") == "오늘\n안녕🙂" && status.Text == "2줄 · 6자", "Write model");
        Tap(1);
        await WaitFor(() => area.Text == "" && status.Text == "1줄 · 0자", "Clear");
    }

    public static async Task Levels(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        var stack = (StackPanel)root.Children.Single();
        var toggle = (ToggleSwitch)((StackPanel)stack.Children[0]).Children[1];
        var text = (TextBlock)stack.Children[1];
        var volume = (Slider)stack.Children[2];
        var bar = (ProgressBar)stack.Children[3];
        var reset = (Button)stack.Children[4];
        await WaitFor(() => text.Text == "음량 35%" && volume.Value == 35 && bar.Value == 35, "Initial");
        Require(toggle.IsOn && volume.Minimum == 5 && AutomationProperties.GetName(toggle) == "효과음 사용","Toggle or slider");
        volume.Value = 81;
        await WaitFor(() => text.Text == "음량 81%" && bar.Value == 81, "Volume adjustment");
        toggle.IsOn = false;
        await WaitFor(() => !volume.IsEnabled && text.Text == "음소거" && bar.Value == 0, "Mute");
        var peer = new ButtonAutomationPeer(reset);
        ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        await WaitFor(() => toggle.IsOn && volume.IsEnabled && volume.Value == 35 && bar.Value == 35, "Reset");
    }

    public static async Task Tiles(Grid root, bool gallery)
    {
        await WaitFor(() => root.IsLoaded, "No window");
        var column = (StackPanel)root.Children.Single();
        var selection = (TextBlock)column.Children[0];
        void Tap(UIElement button)
        {
            var peer = new ButtonAutomationPeer((Button)button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        if (!gallery)
        {
            var rows = (StackPanel)column.Children[1];
            Button Tile(int i) => (Button)((StackPanel)rows.Children[i / 4]).Children[i % 4];
            await WaitFor(() => Tile(0).ActualWidth == 62 && Tile(8).ActualHeight == 48, "Cell sizes");
            var a = Tile(0).TransformToVisual(rows).TransformPoint(default);
            var b = Tile(8).TransformToVisual(rows).TransformPoint(default);
            Require(Math.Abs(a.X-b.X) <= 1 && Math.Abs(b.Y-a.Y-108)<=1, "Partial row");
            Tap(Tile(8));
            await WaitFor(() => selection.Text == "선택 9", "Select cell");
            return;
        }
        var list = (RustNativeKit.RnkitList)column.Children[1];
        var tools = (StackPanel)column.Children[2];
        Button? Cell(int i) => (list.Rows.TryGetElement((i-1)/3) as Grid)?.Children.OfType<StackPanel>()
            .SingleOrDefault()?.Children.OfType<Button>().ElementAtOrDefault((i-1)%3);
        await WaitFor(() => Cell(1)!=null && list.Scroll.ExtentHeight == 33334*68, "Virtual rows");
        Require(list.Binds < 50, "Should not create all rows");
        Tap(tools.Children[1]);
        await WaitFor(() => Cell(100000)!=null, "End");
        Tap(Cell(100000)!);
        await WaitFor(() => selection.Text=="선택 100000", "End selection");
        Tap(tools.Children[2]);
        await WaitFor(() => Cell(100003)!=null && Cell(100001)!=null, "Append");
        Tap(Cell(100001)!);
        await WaitFor(() => selection.Text=="선택 100001", "New selection");
        Tap(tools.Children[0]);
        await WaitFor(() => Cell(2)!=null, "Start");
        Tap(Cell(2)!);
        await WaitFor(() => selection.Text=="선택 2", "Recycle");
    }

    public static async Task Cards(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        var column=(StackPanel)root.Children.Single();
        var list=(RustNativeKit.RnkitList)column.Children[0];
        var buttons=(StackPanel)column.Children[1];
        // An explicitly sized label can use a grid to align its native text.
        var status=column.Children[2] is Grid box ? box.Children.OfType<TextBlock>().Single() :
            (TextBlock)column.Children[2];
        StackPanel? Row(int i) => (list.Rows.TryGetElement(i) as Grid)?.Children.OfType<StackPanel>().SingleOrDefault();
        Button? Pick(int i) => Row(i)?.Children.OfType<Button>().SingleOrDefault();
        void Press(UIElement button)
        {
            var peer=new ButtonAutomationPeer((Button)button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        await WaitFor(()=>Pick(1)!=null, "No card controls");
        Console.WriteLine($"100000 cards, {list.Binds} initial bindings, extent {list.Scroll.ExtentHeight}");
        Require(list.Binds<50 && list.Scroll.ExtentHeight==7600000, "Card virtualization");
        Press(Pick(1)!);
        await WaitFor(()=>status.Text=="Selected 1000001" && Pick(1)?.Content as string=="Picked","Pick");
        if (Environment.GetEnvironmentVariable("RNKIT_CAPTURE") is string path)
            await Capture(root,path);
        var other=Pick(0);
        Press(buttons.Children[1]);
        await WaitFor(()=>((Row(1)?.Children[0] as StackPanel)?.Children[1] as TextBlock)?.Text=="수정된 메시지","Edit");
        Require(ReferenceEquals(other,Pick(0)),"Unrelated row replaced");
        Press(buttons.Children[2]);
        await WaitFor(()=>Pick(99999)?.Content as string=="Pick","Recycling");
        Press(buttons.Children[3]);
        await WaitFor(()=>Pick(1)?.Content as string=="Picked","Restore");
        var original=Pick(1);
        var before=list.Binds;
        Press(buttons.Children[0]);
        await WaitFor(()=>Pick(101)?.Content as string=="Picked" && Math.Abs(list.Scroll.VerticalOffset-7600)<1,"Prepend");
        Require(list.Binds==before && ReferenceEquals(Pick(101),original),"Recreated a visible card");
        Press(buttons.Children[0]);
        Press(buttons.Children[0]);
        await WaitFor(()=>Pick(301)?.Content as string=="Picked" && Math.Abs(list.Scroll.VerticalOffset-22800)<1,
            "Consecutive prepends");
        Require(list.Binds==before && ReferenceEquals(Pick(301),original),"Recreated a card after multiple arrivals");
        Console.WriteLine($"Cards kept original button across 300 inserts, {list.Binds-before} new bindings");
        Press(buttons.Children[4]);
        await WaitFor(()=>Pick(301)?.Content as string=="Pick","Clear");
        Require(list.Binds<500,"Unbounded rows");
    }

    // WinUI's template can override a button's local properties in a
    // visual state. Inspect the output of the actual control as well.
    private static async Task RequirePixels(FrameworkElement view,
        Func<byte,byte,byte,byte,bool> matches, string message, double share = 0.25)
    {
        for (int i=0;i<12;i++)
        {
            var rendered = new Microsoft.UI.Xaml.Media.Imaging.RenderTargetBitmap();
            await rendered.RenderAsync(view);
            var pixels = await rendered.GetPixelsAsync();
            var bytes = new byte[pixels.Length];
            using (var reader = Windows.Storage.Streams.DataReader.FromBuffer(pixels)) reader.ReadBytes(bytes);
            int count = 0;
            for (int p=0;p+3<bytes.Length;p+=4)
                if (matches(bytes[p+2],bytes[p+1],bytes[p],bytes[p+3])) count++;
            if (count>0 && count*4>=bytes.Length*share) return;
            await Task.Delay(25);
        }
        throw new InvalidOperationException(message);
    }
    private static Task RequireButtonFill(Button button)
    {
        var expected=((Microsoft.UI.Xaml.Media.SolidColorBrush)button.Background).Color;
        return RequirePixels(button, (r,g,b,a)=>a>245 && Math.Abs(r-expected.R)<4 &&
            Math.Abs(g-expected.G)<4 && Math.Abs(b-expected.B)<4,"Visible button fill differs from style");
    }

    public static async Task Inbox(Grid root)
    {
        await WaitFor(()=>root.IsLoaded,"Window never loaded");
        root.UpdateLayout();
        var shell=(StackPanel)root.Children.Single();
        var menu=(StackPanel)shell.Children[0];
        var deck=(StackPanel)shell.Children[1];
        StackPanel Page() => (StackPanel)deck.Children.OfType<StackPanel>()
            .Single(p=>p.Visibility==Visibility.Visible).Children.Single();
        var chat=Page();
        var actions=(StackPanel)chat.Children[0];
        var count=(TextBlock)actions.Children[1];
        var list=(RustNativeKit.RnkitList)chat.Children[1];
        var composer=(StackPanel)chat.Children[2];
        var draft=(TextBox)composer.Children[0];
        var send=(Button)composer.Children[1];
        void Tap(Button button)
        {
            Require(button.IsEnabled,"Control is disabled");
            var peer=new ButtonAutomationPeer(button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        Button? Card(int i) => (list.Rows.TryGetElement(i) as Grid)?.Children.FirstOrDefault() as Button;
        Image? Photo(int i) => (Card(i)?.Content as StackPanel)?.Children[0] as Image;
        await WaitFor(()=>Card(0)!=null && list.Scroll.ExtentHeight==7200000,"Initial inbox");
        Require(count.Text=="100,000개" && list.Binds<50,"Initial virtualized rows");
        list.Scroll.ChangeView(null,19,null,true);
        await WaitFor(()=>Math.Abs(list.Scroll.VerticalOffset-19)<1,"Initial scroll");
        var start=list.Scroll.VerticalOffset;
        Require(draft.Focus(FocusState.Keyboard),"Inbox editor focus");
        const string text="한강에서 만나요 🌿";
        draft.Text=text;
        draft.Select(1,2);
        Tap((Button)actions.Children[0]);
        await WaitFor(()=>count.Text=="100,100개" && Math.Abs(list.Scroll.VerticalOffset-start-7200)<1 &&
            Photo(100)?.Source!=null && Photo(101)?.Source!=null,"Inbox page and photos");
        Require(ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot),draft) &&
            draft.Text==text && draft.SelectionStart==1 && draft.SelectionLength==2,"Selection lost");
        async Task Detail(bool save)
        {
            Tap(Card(101)!);
            await WaitFor(()=>!ReferenceEquals(chat,Page()),"Open message");
            var buttons=(StackPanel)Page().Children[2];
            Tap((Button)buttons.Children[save?1:0]);
            await WaitFor(()=>ReferenceEquals(chat,Page()),"Return to inbox");
        }
        await Detail(false);
        await Detail(true);
        Tap((Button)menu.Children[2]);
        await WaitFor(()=>!ReferenceEquals(chat,Page()),"Saved tab");
        Require(((TextBlock)Page().Children[1]).Text=="저녁 구름이 예쁘다","Wrong archived message");
        Tap((Button)menu.Children[1]);
        await WaitFor(()=>ReferenceEquals(chat,Page()),"Return to conversation");
        Require(draft.Text==text && Math.Abs(list.Scroll.VerticalOffset-start-7200)<1,"Conversation reset");
        Tap(send);
        await WaitFor(()=>count.Text=="100,101개" && Card(100100)!=null &&
            Math.Abs(list.Scroll.VerticalOffset-list.Scroll.ScrollableHeight)<1,"Send and follow end");
        Require(draft.Text=="" && !send.IsEnabled && list.Binds<500,"Duplicate send or excessive row bindings");
        await WaitFor(()=>Photo(100100)?.Source!=null && Photo(100099)?.Source!=null && Photo(100098)?.Source!=null,
            "Decoded photos at end of inbox");
        await RequirePixels(Photo(100100)!, (r,g,b,a)=>a>246 && Math.Abs(r-b)>12,
            "Empty thumbnail at end of inbox");
        if (Environment.GetEnvironmentVariable("RNKIT_CAPTURE") is string path) await Capture(root,path);
        await RequireButtonFill((Button)menu.Children[1]);
        await RequireButtonFill(send);
        Console.WriteLine($"inbox, 100,101 entries, {list.Binds} bindings, focus and selection preserved");
    }

    public static async Task History(Grid root)
    {
        await WaitFor(() => root.IsLoaded, "Window never loaded");
        var column=(StackPanel)root.Children.Single();
        var list=(RustNativeKit.RnkitList)column.Children[0];
        var input=(TextBox)column.Children[2];
        var buttons=(StackPanel)column.Children[1];
        void Press(int i)
        {
            var peer=new ButtonAutomationPeer((Button)buttons.Children[i]);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        string? Text(int i) => (list.Rows.TryGetElement(i) as TextBlock)?.Text;
        await WaitFor(()=>Text(2)!=null, "No initial cells");
        Require(list.Clip is Microsoft.UI.Xaml.Media.RectangleGeometry clip &&
            clip.Rect.Height==list.ActualHeight && clip.Rect.Width==list.ActualWidth,"Viewport clipping");
        Console.WriteLine($"100000 rows, {list.Binds} initial bindings, extent {list.Scroll.ExtentHeight}");
        if (Environment.GetEnvironmentVariable("RNKIT_CAPTURE") is string path)
            await Capture(root, path);
        Require(list.Binds<50 && list.Scroll.ExtentHeight==4800000, "Virtualization");
        Press(2);
        await WaitFor(()=>Text(2)?.Contains("수정된")==true, "Edit");
        list.Scroll.ChangeView(null,2400019,null,true);
        await WaitFor(()=>Text(50000)?.StartsWith("1050000")==true,"Jump");
        Require(input.Focus(FocusState.Keyboard),"Input focus");
        input.Text="한🙂글";
        input.Select(1,2);
        var start=list.Scroll.VerticalOffset;
        var anchor=list.Rows.TryGetElement(50000);
        var before=list.Binds;
        Press(0);
        await WaitFor(()=>Text(50100)?.StartsWith("1050000")==true && Math.Abs(list.Scroll.VerticalOffset-start-4800)<1, "Prepend");
        Require(list.Binds==before && ReferenceEquals(anchor,list.Rows.TryGetElement(50100)),
            "Prepend replaced the visible label");
        Press(1);
        await WaitFor(()=>Math.Abs(list.Scroll.VerticalOffset-start-4920)<1,"Resize");
        before=list.Binds;
        Press(3);
        await WaitFor(()=>list.Scroll.ExtentHeight==4804968,"Append");
        Require(list.Binds==before, "Offscreen append rebuilt the viewport");
        Require(Math.Abs(list.Scroll.VerticalOffset-start-4920)<1 && input.SelectionStart==1 && input.SelectionLength==2
            && ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot),input),"Anchor and selection");
        Console.WriteLine($"id 1050000 at {list.Scroll.VerticalOffset} after prepend and resize, {list.Binds} bindings");
        Press(4);
        await WaitFor(()=>Math.Abs(list.Scroll.VerticalOffset-list.Scroll.ScrollableHeight)<1,"End");
        before=list.Binds;
        Press(3);
        await WaitFor(()=>Text(100101)?.StartsWith("1100001")==true,"Follow");
        Require(list.Binds==before+1, "Following the end should bind just the new row");
        Require(list.Binds<500,"Unbounded cell creation");
    }

    public static async Task Pressing(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = Inner<StackPanel>(root.Children.Single());
        var scroll = Inner<ScrollViewer>(column.Children[0]);
        var cards = Inner<StackPanel>(scroll.Content);
        var first = Inner<Button>(cards.Children[0]);
        var content = (UIElement)first.Content;
        var body = Inner<StackPanel>(first.Content);
        var footer = Inner<StackPanel>(column.Children[1]);
        var label = Inner<TextBlock>(footer.Children[0]);
        var toggle = Inner<Button>(footer.Children[1]);
        void Tap(Button button)
        {
            var peer = new ButtonAutomationPeer(button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        await WaitFor(() => first.ActualWidth >= 248 && scroll.ScrollableHeight > 0, "Missing content");
        Require(AutomationProperties.GetName(first) == "오늘의 기록", "Button name");
        Require(body.Children.Count == 2 && !content.IsHitTestVisible, "One action per card");
        Require(first.Focus(FocusState.Keyboard), "Unable to focus");
        await WaitFor(() => ((content as Grid)?.Background as Microsoft.UI.Xaml.Media.SolidColorBrush)?.Color.R == 211, "Focus style");
        Tap(first);
        await WaitFor(() => label.Text == "실행 1회", "Single activation");
        Tap(toggle);
        await WaitFor(() => !first.IsEnabled, "Lock");
        scroll.ChangeView(null,scroll.ScrollableHeight,null,true);
        await WaitFor(() => scroll.VerticalOffset > 50, "Scroll when locked");
        Require(label.Text == "실행 1회", "Unexpected activation");
        Tap(toggle);
        await WaitFor(() => first.IsEnabled, "Unlock");
        Tap(Inner<Button>(cards.Children[3]));
        await WaitFor(() => label.Text == "실행 2회", "Last action");
        Require(ReferenceEquals(first.Content,content), "Content remounted");
    }

    public static async Task Scroll(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = (StackPanel)root.Children.Single();
        var outer = (ScrollViewer)column.Children[0];
        var content = (StackPanel)outer.Content;
        var tools = (ScrollViewer)content.Children[0];
        var actions = (StackPanel)column.Children[1];
        var label = (TextBlock)actions.Children[1];
        void Tap(Button button)
        {
            var peer = new ButtonAutomationPeer(button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        }
        await WaitFor(() => outer.ScrollableHeight > 0 && tools.ScrollableWidth > 0, "Scroll extents");
        Require(!outer.IsVerticalScrollChainingEnabled, "Custom scroll chaining");
        Require(outer.ActualHeight == 188 && tools.ActualWidth == 248, "Viewport bounds");
        Require(label.Text == "처음 · 0", "Unexpected activation on mount");
        tools.ChangeView(tools.ScrollableWidth, null, null, true);
        await WaitFor(() => tools.HorizontalOffset > 100, "Horizontal pan");
        Require(outer.VerticalOffset == 0, "Horizontal pan moved the vertical scroll");
        var strip = (StackPanel)tools.Content;
        Tap((Button)strip.Children[4]);
        await WaitFor(() => label.Text == "처음 · 1", "Nested button");
        Tap((Button)actions.Children[2]);
        await WaitFor(() => label.Text == "끝 · 1" && outer.VerticalOffset > 200, "Jump to end");
        var bottom = outer.VerticalOffset;
        var save = (Button)((Grid)content.Children[7]).Children[1];
        var point = save.TransformToVisual(root).TransformPoint(new Windows.Foundation.Point(32,24));
        var hit = Microsoft.UI.Xaml.Media.VisualTreeHelper.FindElementsInHostCoordinates(point, root).OfType<Button>().FirstOrDefault();
        Require(ReferenceEquals(hit,save), "Wrong button after scroll");
        Require(save.CornerRadius.TopLeft == 12, "Initial corner radius");
        Tap(save);
        await WaitFor(() => label.Text == "끝 · 11", "Overlay action");
        Require(save.CornerRadius.TopLeft == 24, "Reactive corner radius");
        Require(outer.VerticalOffset == bottom, "Offset lost after change");
        Tap((Button)actions.Children[0]);
        await WaitFor(() => label.Text == "처음 · 11" && outer.VerticalOffset == 0, "Jump to start");
        Require(tools.HorizontalOffset > 100, "Nested position lost");
    }

    public static async Task Layers(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = (StackPanel)root.Children.Single();
        var grid = (Grid)column.Children[0];
        var label = (TextBlock)column.Children[1];
        var back = (Button)grid.Children[0];
        var prev = (Button)grid.Children[1];
        var next = (Button)grid.Children[2];
        await WaitFor(() => back.ActualWidth > 0, "Layer layout");
        var a = back.TransformToVisual(grid).TransformPoint(default);
        var b = prev.TransformToVisual(grid).TransformPoint(default);
        var c = next.TransformToVisual(grid).TransformPoint(default);
        Require(Math.Abs(a.X - 12) <= 1 && Math.Abs(a.Y - 12) <= 1, "Layer padding");
        Require(Math.Abs(b.X - a.X) <= 1 && Math.Abs(b.Y + prev.ActualHeight - a.Y - back.ActualHeight) <= 1, "Bottom start");
        Require(Math.Abs(c.Y - a.Y - 6) <= 1 && Math.Abs(c.X + next.ActualWidth - a.X - back.ActualWidth + 12) <= 1, "Top end");
        Require(!prev.IsEnabled && label.Text == "1 / 12쪽", "Initial layers");
        foreach (var (button, page) in new[] { (next, 2), (prev, 1), (next, 2), (back, 1) })
        {
            var point = button.TransformToVisual(root).TransformPoint(
                new Windows.Foundation.Point(button.ActualWidth / 2, button.ActualHeight / 2));
            var hit = Microsoft.UI.Xaml.Media.VisualTreeHelper.FindElementsInHostCoordinates(point, root)
                .OfType<Button>().FirstOrDefault();
            Require(ReferenceEquals(hit, button), $"Hit test for {button.Content} returned {hit?.Content}");
            var peer = new ButtonAutomationPeer(button);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
            await WaitFor(() => label.Text == $"{page} / 12쪽" && prev.IsEnabled == (page > 1), "Layer action");
        }
        var track = (Grid)column.Children[2];
        var moving = (Button)track.Children[1];
        bool At(double x, double y)
        {
            var origin = moving.TransformToVisual(track).TransformPoint(default);
            return Math.Abs(origin.X - x) <= 1 && Math.Abs(origin.Y - y) <= 1;
        }
        Require(At(8.5, 6), "Absolute position");
        foreach (var (x,y) in new[] { (167.5, 10), (8.5, 6) })
        {
            var point = moving.TransformToVisual(root).TransformPoint(
                new Windows.Foundation.Point(moving.ActualWidth / 2, moving.ActualHeight / 2));
            var hit = Microsoft.UI.Xaml.Media.VisualTreeHelper.FindElementsInHostCoordinates(point, root).OfType<Button>().FirstOrDefault();
            Require(ReferenceEquals(hit, moving), "Translated hit test");
            var peer = new ButtonAutomationPeer(moving);
            ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
            await WaitFor(() => At(x,y), "Translated position");
        }
    }

    public static async Task Fields(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = Inner<StackPanel>(root.Children.Single());
        var draft = Inner<TextBox>(column.Children[0]);
        var preview = Inner<TextBlock>(column.Children[1]);
        var code = Inner<TextBox>(column.Children[2]);
        var number = Inner<TextBlock>(column.Children[3]);
        var actions = Inner<StackPanel>(column.Children[4]);
        Require(draft.PlaceholderText == "메시지" && code.PlaceholderText == "숫자만", "Hints");
        await WaitFor(() => draft.ActualWidth > 0 && code.ActualHeight > 0, "Layout");
        var first = draft.TransformToVisual(column).TransformPoint(default);
        var second = code.TransformToVisual(column).TransformPoint(default);
        Console.WriteLine($"Fields {draft.ActualWidth} x {draft.ActualHeight}, {code.ActualWidth} x {code.ActualHeight}, delta {second.Y - first.Y}");
        foreach (var field in new[] { draft, code })
            Require(Math.Abs(field.ActualWidth - 220) < 1 && Math.Abs(field.ActualHeight - 48) < 1, "Input frame");
        Require(Math.Abs(second.X - first.X) < 1 && Math.Abs(second.Y - first.Y - 94) <= 2, "Field alignment and spacing");
        if (Environment.GetEnvironmentVariable("RNKIT_CAPTURE") is string path)
            await Capture(root, path);
        Require(draft.Focus(FocusState.Keyboard), "Cannot focus input");
        draft.Text = "한🙂글";
        await WaitFor(() => preview.Text == "한🙂글", "Committed text not reflected");
        draft.Select(1, 2);
        var peer = new ButtonAutomationPeer(Inner<Button>(actions.Children[0]));
        ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        await WaitFor(() => (Inner<TextBlock>(actions.Children[1])).Text == "1", "Counter");
        Require(draft.SelectionStart == 1 && draft.SelectionLength == 2 &&
                ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot), draft), "Selection or focus lost");
        code.Text = "123";
        await WaitFor(() => number.Text == "123", "Digits");
        code.Text = "1x23";
        await WaitFor(() => code.Text == "123" && number.Text == "123", "Invalid edit accepted");
        peer = new ButtonAutomationPeer(Inner<Button>(actions.Children[2]));
        ((IInvokeProvider)peer.GetPattern(PatternInterface.Invoke)).Invoke();
        await WaitFor(() => draft.Text == "" && code.Text == "" && preview.Text == "", "Clear");
    }

    public static async Task Run(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = (StackPanel)root.Children.Single();
        var rows = column.Children.Cast<StackPanel>().ToArray();
        var labels = rows.Select(row => (TextBlock)row.Children[1]).ToArray();
        var minus = (Button)rows[1].Children[0];
        var plus = (Button)rows[1].Children[2];
        Require(labels.Select(v => v.Text).SequenceEqual(new[] {"0","0","0"}), "Initial labels");
        await WaitFor(() => plus.ActualWidth > 0 && rows[2].ActualHeight > 0, "Layout did not complete");
        Require(column.Spacing == 12 && column.Padding.Left == 4, "Column spacing or padding");
        foreach (var row in rows)
        {
            Require(row.Spacing == 12 && ((TextBlock)row.Children[1]).MinWidth == 36, "Row layout");
            foreach (var action in row.Children.OfType<Button>())
            {
                Require(action.ActualWidth >= 48 && action.ActualHeight >= 48, "Button minimum size");
            }
        }
        var styled = (Button)rows[2].Children[2];
        Require(styled.CornerRadius.TopLeft == 14 &&
                styled.Background is Microsoft.UI.Xaml.Media.SolidColorBrush brush &&
                brush.Color is { R: 47, G: 85, B: 230 }, "Custom button surface");
        Require(minus.Focus(FocusState.Keyboard), "Cannot focus minus");
        var options = new FindNextElementOptions { SearchRoot = root };
        Require(FocusManager.TryMoveFocus(FocusNavigationDirection.Next, options), "Focus traversal failed");
        await WaitFor(() => ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot), plus), "Expected middle plus focus");
        var peer = new ButtonAutomationPeer(plus);
        var invoke = (IInvokeProvider)peer.GetPattern(PatternInterface.Invoke);
        for (var n = 1; n <= 10; n++)
        {
            invoke.Invoke();
            await WaitFor(() => labels[1].Text == n.ToString(), "Button action failed");
        }
        Require(labels[0].Text == "0" && labels[2].Text == "0", "Another counter changed");
        Require(rows[1].Children[1] == labels[1] && rows[1].Children[2] == plus, "Controls replaced");
        Require(ReferenceEquals(FocusManager.GetFocusedElement(root.XamlRoot), plus), "Focus lost on update");
    }

    // The screen where Rust placed a ToggleSwitch of WinUI between controls of the kit.
    public static async Task Switches(Grid root)
    {
        await WaitFor(() => root.IsLoaded && root.ActualWidth > 0, "Window did not load");
        var column = (StackPanel)root.Children.Single();
        var row = (StackPanel)column.Children[0];
        var label = (TextBlock)row.Children[0];
        var toggle = (ToggleSwitch)row.Children[1];
        var reset = (Button)column.Children[1];
        Require(label.Text == "Off" && !toggle.IsOn, "Initial switch");
        Require(AutomationProperties.GetName(label) == "state", "The label was not lent to the app");
        Require(toggle.OnContent is null && toggle.OffContent is null, "The switch was not configured");
        await WaitFor(() => toggle.ActualWidth > 0 && toggle.ActualHeight > 0, "The switch has no size");
        // Turning the switch writes state, which the label shows.
        toggle.IsOn = true;
        await WaitFor(() => label.Text == "On", "The switch did not write state");
        // The button writes the same state, which the switch follows.
        var invoke = (IInvokeProvider)new ButtonAutomationPeer(reset).GetPattern(PatternInterface.Invoke);
        invoke.Invoke();
        await WaitFor(() => !toggle.IsOn && label.Text == "Off", "The switch did not follow state");
        toggle.IsOn = true;
        await WaitFor(() => label.Text == "On", "The handler of the switch was lost");
        Require(ReferenceEquals(row.Children[1], toggle) && ReferenceEquals(row.Children[0], label), "Controls replaced");
    }
}
