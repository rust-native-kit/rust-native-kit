"""Run against an Android emulator with the counter debug APK installed.

RNKIT_PACKAGE names another installed build, such as `dev.rnkit.counter` for the release APK.
The probes are in the debug APK only.
"""
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

DEVICE = sys.argv[1] if len(sys.argv) > 1 else "emulator-5554"
PACKAGE = os.environ.get("RNKIT_PACKAGE", "dev.rnkit.counter.debug")


def shell(*args):
    return subprocess.check_output(["adb", "-s", DEVICE, "shell", *args], text=True, timeout=20).strip()


def density():
    # The final value is the override density when one is active.
    return int(shell("wm", "density").split()[-1]) / 160


def dump(*, accessibility=False):
    mode = "--compressed " if accessibility else ""
    # Android can briefly have no accessibility root during a transition.
    # Never accept a previous dump, including when dump exits zero with no XML.
    path = f"/data/local/tmp/rnkit-check-{os.getpid()}.xml"
    for attempt in range(4):
        xml = shell(f"rm -f {path}; uiautomator dump {mode}{path} >/dev/null; "
                    f"if test -s {path}; then cat {path}; fi; rm -f {path}")
        if xml:
            nodes = [node for node in ET.fromstring(xml).iter("node") if node.get("package") == PACKAGE]
            if nodes:
                return nodes
        if attempt < 3:
            time.sleep(0.1)
    raise AssertionError("Cannot read the current Android accessibility root for " + PACKAGE)


def frame(node):
    return tuple(map(int, re.findall(r"-?\d+", node.get("bounds"))))


def quiet(pid):
    """Nothing that ran in the process asked Android for a member that it hides from applications."""
    hidden = [line for line in shell("logcat", "-d", "--pid=" + pid, "-v", "brief").splitlines()
              if "Accessing hidden" in line]
    assert not hidden, hidden


def shares(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "shares", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    items = {(n.get("content-desc") or n.get("text")):frame(n) for n in dump(accessibility=True)}
    scale = density()
    def check(px, expected):
        assert abs(px - expected * scale) <= 2.1, (mode,items,px,expected,scale)
    check(abs(items["시작"][0] - items["끝"][0]), 212)
    for name, expected in [("하나",86),("둘",172)]:
        x, _, end, _ = items[name]
        check(end - x, expected)
    for name, expected in [("상단",48),("하단",96)]:
        _, y, _, end = items[name]
        check(end - y, expected)
    print("Android Shares", mode,"OK")


def dialogs(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "dialogs", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(*labels):
        for _ in range(3):
            items = {n.get("text"):frame(n) for n in dump() if n.get("text")}
            if all(s in items for s in labels): return items
        raise AssertionError((mode, labels, items))
    def tap(label):
        x, y = center(read(label)[label])
        shell(f"input tap {x} {y}")
    tap("대화상자")
    read("표지 선택", "민트")
    tap("민트")
    read("표지 · 민트", "닫은 횟수 1")
    tap("시트")
    read("표지 선택", "취소")
    try:
        shell("wm", "user-rotation", "lock", "1")
        read("표지 선택", "민트")
    finally:
        shell("wm", "user-rotation", "lock", "0")
    read("표지 선택", "취소")
    shell("input keyevent KEYCODE_BACK")
    read("표지 · 민트", "닫은 횟수 2")
    tap("대화상자")
    tap("취소")
    read("닫은 횟수 3")
    if PACKAGE.endswith(".debug"):
        tap("시트")
        nodes = dump()
        sheet = next(n for n in nodes if n.get("resource-id").endswith("/design_bottom_sheet"))
        left, top, right, bottom = frame(sheet)
        handle = next(n for n in nodes if n.get("class") == "android.widget.ImageView" and n.get("content-desc"))
        x, y = center(frame(handle))
        assert left < x < right and top < y < bottom, (mode, x, y, frame(sheet))
        # Release inside the sheet, clear of the system gesture bar, even on tablets.
        # Give a software-rendered high-density emulator several input frames.
        # Cross the displacement threshold without requiring a high velocity fling.
        shell(f"input swipe {x} {y} {x} {bottom-(bottom-top)//20} 950")
        read("표지 · 민트", "닫은 횟수 4")
    tap("시트")
    tap("코발트")
    read("표지 · 코발트", "닫은 횟수 5" if PACKAGE.endswith(".debug") else "닫은 횟수 4")
    print("Android Dialogs", mode, "OK")


def sample_area(mode, rect, logical_width, logical_height):
    import struct
    left, top, right, bottom = rect
    w, h = right - left, bottom - top
    def location(x,y):
        return int(left+w*x/logical_width),int(top+h*y/logical_height)
    def pixels(*expected, ink=None):
        raw=subprocess.check_output(["adb","-s",DEVICE,"exec-out","screencap 2>/dev/null"],timeout=10)
        width,height,kind=struct.unpack_from("<III",raw)
        offset=len(raw)-4*width*height
        assert kind in (1,2) and offset in (12,16), (kind,offset)
        for x,y,goal in expected:
            col,row=location(x,y)
            pos=offset+4*(width*row+col)
            actual=tuple(raw[pos:pos+3])
            assert max(abs(a-b) for a,b in zip(actual,goal))<=8, (mode,x,y,actual,goal)
        if ink is not None:
            # A successful tap alone does not prove that the label is visible.
            for row in range(top+h//4, bottom-h//4, 2):
                start = offset+4*(width*row+left+w//5)
                end = offset+4*(width*row+right-w//5)
                for pos in range(start, end, 8):
                    if all(abs(raw[pos+i]-ink[i]) <= 16 for i in range(3)):
                        return
            raise AssertionError((mode, "no visible label", ink, rect))
    return location, pixels


def ink(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "ink", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    # read only the emulator's app UI
    def read(label):
        for _ in range(3):
            items={n.get("content-desc") or n.get("text"):n for n in dump()}
            if label in items: return items
        raise AssertionError((mode,label,list(items)))
    items=read("밤하늘 엽서")
    left,top,right,bottom=frame(items["밤하늘 엽서"])
    w,h=right-left,bottom-top
    assert abs(w-264*density())<=2 and abs(h-174*density())<=2
    location, pixels = sample_area(mode, (left, top, right, bottom), 264, 174)
    pixels((200,42,(252,210,135)),(110,87,(26,40,79)))
    x1,y1=location(33,87)
    x2,y2=location(230,87)
    shell(f"input swipe {x1} {y1} {x2} {y2} 360")
    items=read("1획")
    pixels((110,87,(255,246,214)))
    x,y=center(frame(items["한 획 취소"]))
    shell(f"input tap {x} {y}")
    items=read("0획")
    pixels((110,87,(26,40,79)))
    assert items["한 획 취소"].get("enabled")=="false"
    shell(f"input tap {x1} {y1}")
    read("1획")
    try:
        shell("wm","user-rotation","lock","1")
        read("1획")
    finally:
        shell("wm","user-rotation","lock","0")
    items=read("1획")
    x,y=center(frame(items["모두 지우기"]))
    shell(f"input tap {x} {y}")
    read("0획")
    print("Android Ink", mode,"OK")


def orbit(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "orbit", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def wait(label):
        for _ in range(4):
            items={n.get("content-desc") or n.get("text"):n for n in dump()}
            if label in items: return items
        raise AssertionError((label,list(items)))
    a,b,c,d=frame(wait("별자리")["별자리"])
    x,y=(a+c)//2,(b+d)//2
    shell(f"input tap {x} {y}")
    wait("색 변경")
    shell(f"input tap {x} {y};input tap {x} {y}")
    wait("위치 복원")
    shell(f"input swipe {x} {y} {x} {y} 750")
    wait("빛 전환")
    shell(f"input swipe {x} {y} {x+100} {y-50} 190")
    a,b,c,d=frame(wait("별 이동")["처음으로"])
    shell(f"input tap {(a+c)//2} {(b+d)//2}")
    wait("별을 움직여 보세요")
    print("Android Orbit", mode,"OK")


def predictive():
    """Use a gesture-navigation emulator on API 34+ with animations on."""
    import struct
    assert int(shell("getprop ro.build.version.sdk")) >= 34
    assert shell("settings get secure navigation_mode") == "2", "Use gesture navigation"
    assert shell("settings get global animator_duration_scale") not in ("0", "0.0")
    shell("wm user-rotation lock 0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "chapters", "--es", "mode", "rust")

    def read():
        return {n.get("text") or n.get("content-desc"): frame(n) for n in dump(accessibility=True)}

    def tap(label):
        x, y = center(read()[label])
        shell(f"input tap {x} {y}")

    tap("한 줄 쓰기")
    tap("오늘의 한 줄")
    shell("input text Mira")
    # Switch tabs to dismiss the keyboard. The editor should retain its
    # value but not an active input session or blinking caret.
    tap("대화")
    tap("일기")
    editor = read()
    assert "Mira" in editor, editor
    left, top, right, bottom = editor["Mira"]
    y = (top + bottom) // 2

    def content():
        raw = subprocess.check_output(["adb", "-s", DEVICE, "exec-out", "screencap"], timeout=10)
        width, height, kind = struct.unpack_from("<III", raw)
        start = len(raw) - 4 * width * height
        assert kind in (1, 2) and start in (12, 16)
        # Exclude system chrome, edge affordances and the fixed tab bar.
        section = b"".join(
            raw[start + 4 * (w * width + left):start + 4 * (w * width + right)]
            for w in range(top, bottom)
        )
        return width, section

    width, initial = content()
    blue = bytes((47, 85, 230, 255))
    assert blue not in initial
    for side in ("left", "right"):
        def x(part):
            value = max(1, round(part * width))
            return value if side == "left" else width - value - 1

        def move(kind, part):
            return f"input motionevent {kind} {x(part)} {y}"

        try:
            shell("; ".join([move("DOWN", 0), move("MOVE", .07),
                             move("MOVE", .22), move("MOVE", .40)]))
            time.sleep(.45)
            _, preview = content()
            # The blue card of the previous page should be partially visible.
            assert preview.count(blue) > 40, (side, "no preview")
        finally:
            shell("; ".join([move("MOVE", .19), move("MOVE", .03), move("CANCEL", 0)]))
        assert read() == editor
        assert content()[1] == initial, (side, "residual transform or layer")

    shell(f"input swipe {width - 2} {y} {width // 5} {y} 450")
    items = read()
    assert "한 줄 쓰기" in items and "Mira" not in items, items
    quiet(shell("pidof", PACKAGE))
    print("Android Chapters both edges preview/cancel, draft, pixel restore and commit OK")


def chapters(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "chapters", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(key):
        for _ in range(5):
            nodes = dump(accessibility=True)
            items = {n.get("text") or n.get("content-desc"):n for n in nodes}
            if key in items: return items
        raise AssertionError((key,list(items)))

    def tap(label):
        x,y = center(frame(read(label)[label]))
        shell(f"input tap {x} {y}")

    tap("한 줄 쓰기")
    editor = next(n for n in read("기억할 한 줄").values() if n.get("class") == "android.widget.EditText")
    x,y = center(frame(editor))
    shell(f"input tap {x} {y}")
    shell("input text Mira")
    read("Mira")
    tap("대화")
    assert "Mira" not in read("대화 열기")
    tap("대화 열기")
    tap("책갈피")
    assert "대화 닫기" not in read("산책길의 사진 한 장")
    tap("일기")
    read("Mira")
    tap("저장")
    assert "Mira" in read("한 줄 쓰기")
    tap("대화")
    read("대화 닫기")
    try:
        shell("wm","user-rotation","lock","1")
        time.sleep(0.75)
        read("대화 닫기")
        shell("input keyevent KEYCODE_BACK")
        assert "대화 닫기" not in read("대화 열기")
    finally:
        shell("wm","user-rotation","lock","0")
    tap("일기")
    assert "Mira" in read("한 줄 쓰기")
    print("Android Chapters", mode,"OK")


def tints(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "tints", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(key):
        for _ in range(3):
            items = {n.get("text"):n for n in dump()}
            if key in items: return items
        raise AssertionError((key,list(items)))

    def tap(node):
        x,y = center(frame(node))
        shell(f"input tap {x} {y}")
    items=read("기록 남기기")
    save=items["기록 남기기"]
    bounds=frame(save)
    assert abs((bounds[2]-bounds[0])/density()-230)<=1
    assert abs((bounds[3]-bounds[1])/density()-52)<=1
    tap(save)
    tap(read("기록 1개")["잠그기"])
    locked=read("풀기")
    assert locked["기록 남기기"].get("enabled")=="false"
    tap(save)
    tap(locked["색 바꾸기"])
    tap(locked["풀기"])
    ready=read("잠그기")
    assert "기록 1개" in ready and ready["기록 남기기"].get("enabled")=="true"
    assert frame(ready["기록 남기기"])==bounds
    tap(save)
    read("기록 2개")
    print("Android Tints", mode,"OK")


def adaptive(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "adaptive", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def wait(*keys):
        for _ in range(5):
            items={n.get("text"):n for n in dump() if n.get("text")}
            if all(k in items for k in keys): return items
        raise AssertionError((keys,list(items)))
    def tap(node):
        x,y=center(frame(node))
        shell(f"input tap {x} {y}")
    items=wait("기록 0개","반전")
    dark="다크 모드" in items
    original="다크 모드" if dark else "라이트 모드"
    opposite="라이트 모드" if dark else "다크 모드"
    tap(items["기록 0개"])
    tap(items["반전"])
    tap(wait(opposite,"기록 1개")["시스템"])
    wait(original,"기록 1개")
    try:
        shell("wm","user-rotation","lock","1")
        time.sleep(0.8)
        items=wait(original,"기록 1개")
        assert any(label.startswith("가로 ·") for label in items), list(items)
        # This setting is only changed on an emulator and restored in finally.
        old=shell("cmd uimode night").split(":")[-1].strip()
        if old in ("yes","no") and DEVICE.startswith("emulator-"):
            try:
                shell("cmd uimode night "+("no" if old=="yes" else "yes"))
                wait(opposite,"기록 1개")
            finally:
                shell("cmd uimode night "+old)
            wait(original,"기록 1개")
    finally:
        shell("wm","user-rotation","lock","0")
    print("Android Adaptive", mode,"OK")


def regions(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "regions", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(*keys):
        for _ in range(5):
            entries = {n.get("text"):n for n in dump() if n.get("text")}
            if all(k in entries for k in keys): return entries
        raise AssertionError((keys,list(entries)))

    def tap(node):
        x, y=center(frame(node))
        shell(f"input tap {x} {y}")
    tap(read("하루 한 줄","아침 · 공감 0")["아침 · 공감 0"])
    tap(read("아침 · 공감 1")["편집"])
    tap(read("한 줄 쓰기")["예시"])
    tap(read("봄날의 산책")["다른 장면"])
    entries=read("저녁 · 공감 0","봄날의 산책")
    assert entries["봄날의 산책"].get("class").endswith("EditText")
    tap(entries["완료"])
    entries=read("봄날의 산책","편집")
    assert entries["봄날의 산책"].get("class").endswith("TextView")
    tap(entries["다른 장면"])
    read("아침 · 공감 0","봄날의 산책")
    print("Android Regions", mode,"OK")


def motion(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "motion", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(*keys):
        for _ in range(6):
            entries={n.get("text"):frame(n) for n in dump() if n.get("text")}
            if all(k in entries for k in keys): return entries
        raise AssertionError((keys,list(entries)))
    def tap(rect):
        x,y=center(rect)
        shell(f"input tap {x} {y}")
    items=read("이동","추억 0")
    start=center(items["추억 0"])[0]
    dp=density()
    tap(items["이동"])
    time.sleep(0.72)
    right=read("오른쪽","추억 0")
    moved=center(right["추억 0"])[0]
    assert abs((moved-start)/dp-68)<2, (start,moved,dp,right)
    tap(right["추억 0"])
    tap(read("추억 1")["돌아오기"])
    time.sleep(0.46)
    assert abs(center(read("왼쪽","추억 1")["추억 1"])[0]-start)<2*dp
    tap(items["이동"])
    tap(items["처음"])
    assert abs(center(read("왼쪽","추억 1")["추억 1"])[0]-start)<2*dp
    print("Android Motion", mode,"OK")


def dock(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "dock", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(key):
        for _ in range(6):
            entries={n.get("text"):frame(n) for n in dump() if n.get("text")}
            if "책갈피" in entries and any(k.startswith(key) for k in entries): return entries
        raise AssertionError((key,list(entries)))
    items=read("밀어서 이동")
    start,y=center(items["책갈피"])
    dp=density()
    ax,ay=center(items["자동 이동"])
    sx,sy=center(items["멈춤"])
    rx,ry=center(items["처음"])
    shell(f"input tap {ax} {ay}; sleep 0.68; input tap {sx} {sy}")
    end=read("멈춤 ·")
    sample=float(next(k.split(" · ")[1] for k in end if k.startswith("멈춤 ·")))
    stopped=center(end["책갈피"])[0]
    assert abs(sample)<66 and abs((stopped-start)/dp-74-sample)<2,(start,stopped,sample)
    assert abs(center(read("멈춤 ·")["책갈피"])[0]-stopped)<dp
    shell(f"input swipe {stopped} {y} {int(start+135*dp)} {y} 400")
    time.sleep(0.55)
    right=read("오른쪽 고정")
    assert abs((center(right["책갈피"])[0]-start)/dp-148)<2,right
    shell(f"input tap {rx} {ry}")
    assert abs(center(read("밀어서 이동")["책갈피"])[0]-start)<dp
    print("Android Dock", mode,"OK")


def reveal(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "reveal", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(label):
        for _ in range(7):
            entries={n.get("text"):frame(n) for n in dump() if n.get("text")}
            if label in entries: return entries
        raise AssertionError((label,list(entries)))
    initial=read("시작 전")
    def tap(key):
        x,y=center(initial[key])
        return f"input tap {x} {y}"
    def offset(items):
        return (center(items["오늘의 도구"])[0]-center(initial["오늘의 도구"])[0])/density()
    shell(tap("재생")+"; sleep 0.28; "+tap("멈춤"))
    mid=offset(read("일시정지"))
    assert 0<mid<14,mid
    assert abs(mid-offset(read("일시정지")))<0.7
    shell(tap("계속"))
    assert abs(offset(read("완료 1"))-14)<1
    shell(tap("절반"))
    half=offset(read("절반"))
    assert 10<half<14, half
    shell(tap("되감기"))
    assert abs(offset(read("완료 2")))<1
    shell(tap("재생")+"; sleep 0.2; "+tap("취소"))
    read("취소됨")
    time.sleep(1.4)
    read("취소됨")
    print("Android Reveal", mode,"OK")


def focus(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "focus", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(expected):
        for _ in range(4):
            nodes = dump(accessibility=True)
            items = {n.get("text"): n for n in nodes}
            if expected in items:
                return items, [n for n in nodes if n.get("class") == "android.widget.EditText"]
        raise AssertionError((expected, list(items)))
    def tap(items, key):
        x, y = center(frame(items[key]))
        shell(f"input tap {x} {y}")
    initial, _ = read("제목 0자 · 본문 0자")
    tap(initial, "제목")
    shell("input text abc")
    first, fields = read("제목 3자 · 본문 0자")
    assert fields[0].get("text") == "abc" and fields[0].get("focused") == "true"
    tap(first, "본문")
    _, fields = read("제목 3자 · 본문 7자")
    assert fields[1].get("focused") == "true"
    shell("input text def")
    final, fields = read("제목 3자 · 본문 3자")
    assert fields[1].get("text") == "def"
    tap(final, "완료")
    _, fields = read("제목 3자 · 본문 3자")
    assert not any(n.get("focused") == "true" for n in fields)
    print("Android Focus", mode,"OK")


def profile(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "profile", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    title = "시원과 지은이 함께 기록하는 아주 긴 이름의 여행 다이어리"
    def read(key):
        for _ in range(4):
            values = {n.get("text"):frame(n) for n in dump(accessibility=True) if n.get("text")}
            if key in values and title in values:
                return values
        raise AssertionError((mode, key, values))
    def tap(items, key):
        x, y = center(items[key])
        shell(f"input tap {x} {y}")
    scale = density()
    initial = read("크게 보기")
    x, y, right, bottom = initial[title]
    assert abs((right - x) / scale - 144) < 2, initial
    assert (initial["설정"][0] - right) / scale >= 8, initial
    tap(initial, "크게 보기")
    large = read("한 줄로")
    assert large[title][3] - large[title][1] > (bottom - y) * 1.5, large
    assert large["설정"][0] == initial["설정"][0], (large, initial)
    tap(large, "설정")
    selected = read("열기 1회")
    tap(selected, "한 줄로")
    assert read("크게 보기")[title] == initial[title]
    print("Android Profile", mode,"OK")


def covers(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "covers", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(label):
        for _ in range(4):
            items={n.get("content-desc") or n.get("text"):n for n in dump()}
            if label in items: return items
        raise AssertionError((mode,label,list(items)))
    bounds = frame(read("표지 바꾸기")["표지 바꾸기"])
    left,top,right,bottom = bounds
    assert abs(right-left-252*density())<=2 and abs(bottom-top-112*density())<=2, bounds
    location, pixels = sample_area(mode, bounds, 252, 112)
    pixels((20,56,(47,82,204)),(232,56,(124,56,171)))
    x,y = location(126,56)
    shell(f"input tap {x} {y}")
    after = read("초록 표지")
    assert frame(after["표지 바꾸기"]) == (left,top,right,bottom)
    pixels((20,56,(18,119,101)),(232,56,(18,119,101)))
    shell(f"input tap {x} {y}")
    read("보라 표지")
    pixels((20,56,(47,82,204)))
    print("Android Covers", mode,"OK")


def swatches(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "swatches", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def read(label):
        for _ in range(4):
            items={n.get("content-desc") or n.get("text"):frame(n) for n in dump(accessibility=True)}
            if label in items and all(k in items for k in ("바다","숲","노을","저장")):
                return items
        raise AssertionError((mode,label,items))
    boxes = read("저장 전")
    scale = density()
    sea,forest,sunset,save = (boxes[k] for k in ("바다","숲","노을","저장"))
    def near(distance,expected):
        assert abs(distance/scale-expected)<1.6, (mode,boxes,distance/scale,expected)
    near(sea[2]-sea[0],64)
    near(forest[0]-sea[0],76)
    near(sunset[0]-sea[0],152)
    near(save[0]-sea[0],140)
    near(forest[3]-sea[3],0)
    near(sunset[3]-sea[3],0)
    near(save[1]-sea[3],23)
    for box in (forest,save):
        x,y=center(box)
        shell(f"input tap {x} {y}")
    assert read("숲 저장됨")["저장"]==save
    print("Android Swatches", mode,"OK")


def spacing(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "spacing", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    scale=density()
    def check(expanded):
        for _ in range(4):
            boxes={n.get("content-desc") or n.get("text"):frame(n) for n in dump(accessibility=True)}
            if "7자 · "+("큰 글씨" if expanded else "기본 글씨") in boxes:break
        else:raise AssertionError((mode,expanded,boxes))
        assert "산책을 마치고" in boxes, (mode,boxes)
        left,right=boxes["촘촘하게"],boxes["여유롭게"]
        assert abs((left[2]-left[0])/scale-(104 if expanded else 124))<1.6, (mode,boxes)
        assert abs((right[0]-left[2])/scale-(16 if expanded else 0))<1.6, (mode,boxes)
        title=boxes["오늘의 문장"]
        return (title[3]-title[1],center(left if expanded else right))
    first,(x,y)=check(False)
    shell(f"input tap {x} {y}")
    larger,(x,y)=check(True)
    assert larger>first, (mode,larger,first)
    shell(f"input tap {x} {y}")
    assert check(False)[0]==first
    print("Android Spacing", mode,"OK")


def work(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "work", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    for expected,button in [("바다 · #A0B1CC","노을"),("노을 · #D69D75","바다"),("바다 · #A0B1CC",None)]:
        for _ in range(5):
            items={n.get("content-desc") or n.get("text"):frame(n) for n in dump(accessibility=True)}
            if expected in items:break
        else:raise AssertionError((expected,items))
        if button:
            x,y=center(items[button])
            shell(f"input tap {x} {y}")
    print("Android Work", mode,"OK")


def reading(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "reading", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def check(saved):
        for _ in range(3):
            nodes=dump(accessibility=True)
            visible={n.get("resource-id"):n for n in nodes}
            action=visible.get("book-action")
            name="여름의 책 "+("삭제" if saved else "저장")
            if action is not None and action.get("content-desc")==name: break
        else: raise AssertionError((mode,[(n.get("resource-id"),n.get("content-desc"),n.get("text")) for n in nodes]))
        assert visible["book-title"].get("text")=="여름의 책"
        assert not visible["book-title"].get("content-desc")
        assert visible["reading-title"].get("text")=="읽고 싶은 책"
        assert action.get("class")=="android.widget.Button"
        return center(frame(action))
    x,y=check(False)
    shell(f"input tap {x} {y}")
    x,y=check(True)
    shell(f"input tap {x} {y}")
    check(False)
    print("Android Reading", mode,"OK")


def inbox(*, standalone=False):
    """Keep the system keyboard attached in the ordinary activity."""
    if standalone:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/.MainActivity")
    else:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
              "--es", "screen", "inbox", "--es", "mode", "rust")
    def wait_for(*labels):
        for _ in range(6):
            items={n.get("text") or n.get("content-desc"):frame(n) for n in dump(accessibility=True)}
            # Recycled actions expose one spoken name with the time and author.
            for name,rect in list(items.items()):
                if name and name.startswith(("하늘, ", "나, ")):
                    items[name.split(", ",2)[-1]] = rect
            if all(name in items for name in labels): return items
        raise AssertionError((labels,items))
    def tap(items,name):
        x,y=center(items[name])
        shell(f"input tap {x} {y}")
    first = "강가를 걷다가 찍었어"
    second = "저녁 구름이 예쁘다"
    start=wait_for(first,second,"100,000개","메시지 쓰기")
    def photo(rect, rgb):
        # The center of the top strip in the 54x48 thumbnail always shows sky.
        _, read = sample_area("inbox", rect, 288, 64)
        for attempt in range(10):
            try:
                read((38, 14, rgb))
                return
            except AssertionError:
                if attempt == 9:
                    raise
                time.sleep(0.15)
    if standalone:
        night = shell("cmd", "uimode", "night").endswith("yes")
        accent, paper, muted = ((172,197,255),(38,44,58),(176,185,204)) if night else (
            (38,72,176),(240,244,252),(83,94,117))
        def paint(items,name,background,foreground):
            _, read = sample_area(name, items[name], 100,100)
            read((16,50,background), ink=foreground)
        photo(start[first], (171,216,238))
        paint(start,"전송",paper,muted)
    tap(start,"메시지 쓰기")
    shell("input", "text","river27")
    draft=wait_for("river27",first,"이전 대화")
    if standalone:
        paint(draft,"전송",accent,paper)
    tap(draft,"이전 대화")
    updated=wait_for("river27",first,"100,100개")
    assert abs((draft[first][1]-draft["river27"][1])-(updated[first][1]-updated["river27"][1]))<=1
    if standalone:
        photo(updated[first], (191,182,238))
    tap(updated,second)
    tap(wait_for("보관하기","돌아가기"),"돌아가기")
    page=wait_for(first,"river27")
    tap(page,second)
    tap(wait_for("보관하기"),"보관하기")
    tap(wait_for("보관함","river27"),"보관함")
    stored = wait_for("대화","마지막으로 보관한 문장",second)
    if standalone:
        paint(stored,"보관함",accent,paper)
        paint(stored,"대화",paper,muted)
    tap(stored,"대화")
    tap(wait_for("river27","전송","100,100개"),"전송")
    last = wait_for("100,101개","river27","메시지 쓰기")
    if standalone:
        paint(last,"전송",paper,muted)
    print("Android inbox ordinary activity, editor, cancel, save, tab, send OK")


def lookup(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "lookup", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    def wait_for(text):
        for _ in range(5):
            items={n.get("text") or n.get("content-desc"):frame(n) for n in dump(accessibility=True)}
            if text in items: return items
        raise AssertionError((text,items))
    items=wait_for("봄을 기다리며")
    x,y=center(items["여름"])
    u,v=center(items["가을"])
    shell(f"input tap {x} {y} && input tap {u} {v}")
    items=wait_for("가을의 문장")
    x,y=center(items["목록에 담기"])
    shell(f"input tap {x} {y}")
    current=wait_for("가을의 문장 · 1회")
    assert "가을의 문장" in current
    print("Android Lookup", mode,"OK")


def notes(mode):
    screen = "notes"
    shell("wm","user-rotation","lock","0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", screen, "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")

    def read(*expected):
        for _ in range(3):
            # The full debug tree includes the decorative TextViews of a single action.
            nodes = dump(accessibility=True)
            items = {(n.get("content-desc") or n.get("text")): n for n in nodes}
            if all(key in items for key in expected):
                return items
        raise AssertionError((mode,expected,list(items)))

    def tap(node):
        x,y = center(frame(node))
        shell(f"input tap {x} {y}")

    items = read("예시", "1줄 · 0자")
    tap(items["예시"])
    items = read("비우기", "2줄 · 6자")
    editor = next(n for n in items.values() if n.get("class") == "android.widget.EditText")
    assert editor.get("text").splitlines() == ["오늘","안녕🙂"]
    tap(items["비우기"])
    items = read("1줄 · 0자")
    editor = next(n for n in items.values() if n.get("class") == "android.widget.EditText")
    tap(editor)
    shell("input text one")
    shell("input keyevent KEYCODE_ENTER")
    shell("input text two")
    read("2줄 · 7자")
    print("Android multiline", mode, "OK")


def levels(mode):
    screen = "levels"
    shell("wm","user-rotation","lock","0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", screen, "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")

    def read(*expected):
        for _ in range(3):
            # The full debug tree includes the decorative TextViews of a single action.
            nodes = dump(accessibility=True)
            items = {(n.get("content-desc") or n.get("text")): n for n in nodes}
            if all(key in items for key in expected):
                return items
        raise AssertionError((mode,expected,list(items)))

    def tap(node):
        x,y = center(frame(node))
        shell(f"input tap {x} {y}")

    items = read("효과음 사용","음량 35%","음량","현재 음량")
    assert items["효과음 사용"].get("checked") == "true"
    assert items["음량"].get("class") == "android.widget.SeekBar"
    assert items["현재 음량"].get("class") == "android.widget.ProgressBar"
    x,y,w,h = frame(items["음량"])
    shell(f"input tap {x + 3*(w-x)//4} {(y+h)//2}")
    items = read("효과음 사용")
    assert "음량 35%" not in items and any(t and t.startswith("음량 ") for t in items), list(items)
    tap(items["효과음 사용"])
    items = read("음소거","음량","초기화")
    assert items["음량"].get("enabled") == "false"
    tap(items["초기화"])
    items = read("효과음 사용","음량 35%","음량")
    assert items["음량"].get("enabled") == "true"
    assert items["효과음 사용"].get("checked") == "true"
    print("Android native levels", mode, "OK")


def grid(mode, screen):
    shell("wm","user-rotation","lock","0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", screen, "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")

    def read(*expected):
        for _ in range(3):
            # The full debug tree includes the decorative TextViews of a single action.
            nodes = dump(accessibility=True)
            items = {(n.get("content-desc") or n.get("text")): n for n in nodes}
            if all(key in items for key in expected):
                return items
        raise AssertionError((mode,expected,list(items)))

    def tap(node):
        x,y = center(frame(node))
        shell(f"input tap {x} {y}")

    if screen == "grid":
        items = read("기록 1", "기록 9")
        x,y,r,b = frame(items["기록 1"])
        u,v,_,_ = frame(items["기록 9"])
        d = density()
        assert abs(r-x-62*d)<2 and abs(b-y-48*d)<2 and abs(u-x)<2 and abs(v-y-108*d)<3
        tap(items["기록 9"])
        read("선택 9")
    else:
        for key, expected in [("끝","기록 100000"),("기록 100000","선택 100000"),
                              ("추가","기록 100003"),("기록 100001","선택 100001"),
                              ("처음","기록 2"),("기록 2","선택 2")]:
            tap(read(key)[key])
            read(expected)
    print("Android", screen, mode, "OK")


def pressing(mode):
    shell("wm","user-rotation","lock","0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "press", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")

    def read(*expected):
        for _ in range(3):
            # The full debug tree includes the decorative TextViews of a single action.
            nodes = dump(accessibility=True)
            items = {(n.get("content-desc") or n.get("text")): n for n in nodes}
            if all(key in items for key in expected):
                return items
        raise AssertionError((mode,expected,list(items)))

    def tap(node):
        x,y = center(frame(node))
        shell(f"input tap {x} {y}")

    items = read("오늘의 기록","함께한 순간","실행 0회")
    first = items["오늘의 기록"]
    assert first.get("class") == "android.widget.Button", first.attrib
    assert first.get("focusable") == "true" and first.get("clickable") == "true", first.attrib
    assert "데일리 다이어리" not in items and "01" not in items
    left,top,right,bottom = frame(first)
    shell(f"input tap {left+(right-left)//8} {(top+bottom)//2}")
    items = read("함께한 순간","실행 1회")
    x,y = center(frame(items["함께한 순간"]))
    shell(f"input swipe {x} {y} {x} {top-110} 270")
    items = read("작은 메모","실행 1회")
    tap(items["작은 메모"])
    items = read("실행 2회","잠그기")
    tap(items["잠그기"])
    items = read("잠금 해제","작은 메모")
    assert items["작은 메모"].get("enabled") == "false"
    tap(items["작은 메모"])
    x,y = center(frame(items["다음 약속"]))
    shell(f"input swipe {x} {y} {x} {y+bottom-top+450} 260")
    items = read("오늘의 기록","실행 2회","잠금 해제")
    tap(items["잠금 해제"])
    items = read("오늘의 기록","잠그기")
    assert items["오늘의 기록"].get("enabled") == "true"
    tap(items["오늘의 기록"])
    read("실행 3회")
    for _ in range(4):
        shell("input keyevent TAB")
        focused = [n for n in dump(accessibility=True) if n.get("focused") == "true" and n.get("content-desc")]
        if focused:
            break
    assert focused and focused[0].get("class") == "android.widget.Button"
    shell("input keyevent ENTER")
    read("실행 4회")
    print("Android custom action, accessibility, keyboard, scroll cancellation and disable passed", mode)


def scrolling(mode):
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "scroll", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")

    def read(*expected):
        for _ in range(4):
            items = {n.get("text"): frame(n) for n in dump() if n.get("text")}
            if all(s in items for s in expected):
                return items
        raise AssertionError((mode,expected,items))

    def tap(items, title):
        x,y = center(items[title])
        shell(f"input tap {x} {y}")

    items = read("사진", "처음 · 0", "월요일")
    first = items["월요일"]
    x,y = center(items["펜"])
    shell(f"input swipe {x} {y} {items['사진'][0]} {y} 260")
    items = read("도장", "처음 · 0", "월요일")
    assert items["월요일"] == first, items
    tap(items, "도장")
    items = read("처음 · 1")
    x,y = center(items["화요일"])
    shell(f"input swipe {x} {y} {x} {first[1] - 180} 260")
    items = read("끝")
    assert "중간 · 1" in items or "끝 · 1" in items, items
    tap(items, "끝")
    items = read("저장", "끝 · 1")
    tap(items,"저장")
    items = read("저장","끝 · 11")
    tap(items,"처음")
    items = read("처음 · 11","도장")
    tap(items,"끝")
    items = read("저장","끝 · 11")
    # Recreate the Activity with both independent offsets away from zero.
    shell("wm","user-rotation","lock","1")
    time.sleep(1)
    items = read("저장","끝 · 11")
    tap(items,"처음")
    read("도장","처음 · 11")
    print("Android nested scroll, input and rotation passed",mode)


def layers(mode):
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "screen", "layers", "--es", "mode", mode,
          "--ez", "packed", "true" if mode == "packed" else "false")
    scale = density()

    def read(page):
        for _ in range(5):
            views = {node.get("text"): node for node in dump()}
            if f"{page} / 12쪽" in views:
                break
        else:
            raise AssertionError((mode, page, views.keys()))
        assert (views["이전 쪽"].get("enabled") == "true") == (page > 1)
        return [frame(views[label]) for label in ("처음으로", "이전 쪽", "다음 쪽")]

    base, prev, nxt = original = read(1)
    assert abs(base[2] - base[0] - 240 * scale) <= 1, original
    assert abs(base[3] - base[1] - 144 * scale) <= 1, original
    assert base[0] == prev[0] and base[3] == prev[3], original
    assert abs(base[2] - nxt[2] - 12 * scale) <= 1, original
    assert abs(nxt[1] - base[1] - 6 * scale) <= 1, original
    for rect, page in [(nxt, 2), (prev, 1), (nxt, 2), (base, 1)]:
        x, y = center(rect)
        shell(f"input tap {x} {y}")
        assert read(page) == original
    def moving():
        return next(frame(n) for n in dump() if n.get("text") == "옮기기")

    first = moving()
    assert abs(first[0] - base[0] + 3.5 * scale) <= 1, first
    for dx, dy in [(159, 4), (0, 0)]:
        x, y = center(moving())
        shell(f"input tap {x} {y}")
        current = moving()
        assert abs(current[0] - first[0] - dx * scale) <= 1, (first, current)
        assert abs(current[1] - first[1] - dy * scale) <= 1, (first, current)
    print(f"Android layers {mode} passed at {scale}x {original}")


def field_frames():
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
          "--es", "mode", "rust", "--es", "screen", "fields")
    scale = density()
    for _ in range(5):
        fields = [frame(n) for n in dump() if n.get("class") == "android.widget.EditText"]
        if len(fields) == 2:
            break
        time.sleep(0.25)
    assert len(fields) == 2, fields
    for left, top, right, bottom in fields:
        assert abs(right - left - 220 * scale) <= 1 and abs(bottom - top - 48 * scale) <= 1, fields
    first, second = fields
    delta = (second[1] - first[1]) / scale
    assert abs(first[0] - second[0]) <= 1 and abs(delta - 94) <= 2, fields
    print(f"Android fields {fields} at {scale}x, delta {delta:.2f} dp")


def switches(made):
    """A view class of the platform in a screen of the kit, across two Activities."""
    def read(expected):
        for _ in range(8):
            nodes = dump()
            label = [n for n in nodes if n.get("content-desc") == "state"]
            toggle = [n for n in nodes if n.get("class") == "android.widget.Switch"]
            reset = [n for n in nodes if n.get("text") == "Reset"]
            if label and toggle and reset:
                shown = (label[0].get("text"), toggle[0].get("checked") == "true")
                if shown == expected:
                    return label[0], toggle[0], reset[0]
            time.sleep(0.3)
        raise AssertionError((expected, [(n.get("class"), n.get("text"), n.get("checked")) for n in nodes]))

    def tap(node):
        x, y = center(frame(node))
        shell(f"input tap {x} {y}")

    shell("wm", "user-rotation", "lock", "0")
    if made:
        # No class has this name: Rust writes the Activity too.
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.counter.Switches")
    else:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
              "--es", "mode", "rust", "--es", "screen", "switches")
    # with_native reached the TextView that the kit created: it carries the description.
    label, toggle, reset = read(("Off", False))
    assert toggle.get("checkable") == "true" and reset.get("class") == "android.widget.Button"
    # The Switch has a size of its own and sits in the row like a kit control.
    scale = density()
    assert abs(frame(toggle)[0] - frame(label)[2] - 12 * scale) <= 1, (frame(label), frame(toggle))
    assert frame(toggle)[2] > frame(toggle)[0] and frame(toggle)[3] > frame(toggle)[1]
    # Android to state to the label.
    tap(toggle)
    read(("On", True))
    # A new Activity gets a new Switch with the value, the listener and the description.
    shell("wm", "user-rotation", "lock", "1")
    time.sleep(1)
    label, toggle, reset = read(("On", True))
    assert frame(label)[2] - frame(label)[0] >= 36 * scale - 1
    tap(toggle)
    read(("Off", False))
    tap(toggle)
    label, toggle, reset = read(("On", True))
    # State to Android.
    tap(reset)
    read(("Off", False))
    shell("wm", "user-rotation", "lock", "0")
    time.sleep(1)
    label, toggle, reset = read(("Off", False))
    tap(toggle)
    read(("On", True))
    pid = shell("pidof", PACKAGE)
    crash = shell("logcat", "-d", "--pid=" + pid, "-s", "AndroidRuntime:E", "-v", "raw")
    assert "FATAL" not in crash, crash
    host = "an Activity that Rust writes" if made else "a Kotlin Activity"
    print(f"Android Switch next to a kit label in {host}: both directions, two rotations OK", flush=True)


def components():
    """Every kind of component of the manifest, each a class that Rust writes."""
    shell("wm", "user-rotation", "lock", "0")
    shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.counter.Home")
    pid = shell("pidof", PACKAGE)
    expect(0)

    def wait(found):
        for _ in range(30):
            lines = [line for line in shell("logcat", "-d", "--pid=" + pid, "-s", "RnkitComponent:I",
                                            "AndroidRuntime:E", "-v", "raw").splitlines()
                     if not line.startswith("---------")]
            if found(lines) or "FATAL EXCEPTION" in " ".join(lines):
                break
            time.sleep(0.3)
        assert found(lines), lines
        return lines

    # Android made the provider before the Activity. Neither name is a class of the APK.
    lines = wait(lambda lines: len(lines) >= 2)
    assert re.fullmatch(r"provider created class=dev\.rnkit\.extend\.ContentProvider_Names_\d+", lines[0]), lines
    assert re.fullmatch(r"activity class=dev\.rnkit\.extend\.Activity_Window_\d+", lines[1]), lines

    # A query from another process. Rust answers on a binder thread.
    rows = shell("content", "query", "--uri", f"content://{PACKAGE}.names/an")
    assert rows.splitlines() == ["Row: 0 name=Hana, length=4", "Row: 1 name=Nana, length=4"], rows
    assert shell("content", "query", "--uri", f"content://{PACKAGE}.names/x") == "No result found.", "x"

    # An ordered broadcast to a receiver of the manifest: am prints the result that Rust set.
    for word in ("hello", "again"):
        sent = shell("am", "broadcast", "-n", PACKAGE + "/dev.rnkit.probe.Heard", "--es", "word", word)
        assert f'data="heard {word}"' in sent, sent
    heard = [line for line in wait(lambda lines: sum("received" in line for line in lines) == 2)
             if line.startswith("received")]
    assert all(re.fullmatch(r"received word=\w+ class=dev\.rnkit\.extend\.BroadcastReceiver_Heard_\d+", line)
               for line in heard), heard

    # A started service. The application is in front, so Android lets it start.
    for word in ("go", "more"):
        started = shell("am", "start-service", "-n", PACKAGE + "/dev.rnkit.probe.Worker", "--es", "word", word)
        assert "Error" not in started, started
        lines = wait(lambda lines: sum(line == "service destroyed" for line in lines) == (1 if word == "go" else 2))
    service = [line for line in lines if line.startswith("service")]
    assert re.fullmatch(r"service created class=dev\.rnkit\.extend\.Service_Worker_\d+", service[0]), service
    # Android makes a new service after the first one stopped itself: the count starts again.
    assert [line for line in service if "class=" not in line] == [
        "service start=1 word=go", "service destroyed", "service start=1 word=more", "service destroyed"], service

    # The process is the one that started, and the screen is still the counter.
    assert shell("pidof", PACKAGE) == pid
    expect(0)
    crash = shell("logcat", "-d", "--pid=" + pid, "-s", "AndroidRuntime:E", "-v", "raw")
    assert "FATAL" not in crash, crash
    quiet(pid)
    print("Android activity, provider, receiver and service that Rust writes OK", flush=True)


def inspect():
    xml = shell("uiautomator dump /data/local/tmp/rnkit.xml >/dev/null && cat /data/local/tmp/rnkit.xml")
    nodes = ET.fromstring(xml).iter("node")
    return [(node.get("text"), tuple(map(int, re.findall(r"-?\d+", node.get("bounds")))))
            for node in nodes if node.get("package") == PACKAGE and node.get("text")]


def expect(middle, landscape=False):
    for _ in range(4):
        items = inspect()
        if len(items) == 9:
            break
        time.sleep(0.3)
    assert [v for v, _ in items] == ["−", "0", "+", "−", str(middle), "+", "−", "0", "+"], items
    bounds = [frame for _, frame in items]
    scale = density()
    def matches(pixels, units):
        assert abs(pixels - units * scale) <= 1, (pixels, units, scale, items)
    for index in (0, 3, 6):
        minus, label, plus = bounds[index:index + 3]
        matches(label[0] - minus[2], 12)
        matches(plus[0] - label[2], 12)
        matches(label[2] - label[0], 36)
        for button in (minus, plus):
            matches(button[2] - button[0], 48)
            matches(button[3] - button[1], 48)
        if index:
            matches(minus[1] - bounds[index - 3][3], 12)
    x, y = center(bounds[4])
    assert (x > y) == landscape, (x, y, landscape)
    return bounds


def center(rect):
    left, top, right, bottom = rect
    return (left + right) // 2, (top + bottom) // 2


def launch(mode):
    # "made": Rust writes the Activity and creates the views. "rust": Rust creates the views
    # in a Kotlin Activity. "direct" and "packed": Kotlin creates them, from commands.
    if mode == "made":
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.counter.Home")
    else:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.CounterActivity",
              "--ez", "packed", "true" if mode == "packed" else "false", "--es", "mode", mode)
    return expect(0)


def burst():
    # Diagnostic only. Compare injected events seen by a Button with its label.
    shell("wm", "user-rotation", "lock", "0")
    for mode in ("kotlin", "direct", "packed"):
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.InputProbeActivity",
              "--es", "mode", mode)
        x, y = center(expect(0)[5])
        pid = shell("pidof", PACKAGE)
        shell("; ".join([f"input tap {x} {y}"] * 9))
        label = inspect()[4][0]
        events = shell("logcat", "-d", "--pid=" + pid, "-s", "RnkitTouch:I", "-v", "raw")
        print(f"9 injected, {events.splitlines()[-1]}, value={label}", flush=True)


def check(mode):
    shell("wm", "user-rotation", "lock", "0")
    bounds = launch(mode)
    x, y = center(bounds[5])
    shell("; ".join([f"input tap {x} {y}; sleep 0.14"] * 9))
    before = expect(9)
    shell(f"input tap {x} {y}")
    after = expect(10)
    assert before[5] == after[5]
    shell("wm", "user-rotation", "lock", "1")
    time.sleep(1)
    rotated = expect(10, True)
    x, y = center(rotated[3])
    shell(f"input tap {x} {y}")
    expect(9, True)
    shell("wm", "user-rotation", "lock", "0")
    time.sleep(1)
    expect(9)
    launch(mode)
    print(f"Android {mode} taps, 9 to 10, two rotations and relaunch OK", flush=True)


if __name__ == "__main__":
    if shell("getprop", "ro.kernel.qemu") != "1" and not DEVICE.startswith("emulator-"):
        sys.exit("Choose an Android emulator")
    if "--installed-inbox" in sys.argv[2:]:
        inbox(standalone=True)
        sys.exit(0)
    if {"--pinch", "--fields", "--history", "--cards", "--photos", "--inbox"}.intersection(sys.argv[2:]):
        modes = []
        if "--inbox" in sys.argv[2:]:
            inbox()
            modes.append("inbox")
        if "--pinch" in sys.argv[2:]:
            modes.append("pinch")
        if "--fields" in sys.argv[2:]:
            field_frames()
            modes.extend(("rust", "direct", "packed"))
        if "--history" in sys.argv[2:]:
            modes.append("history")
        if "--cards" in sys.argv[2:]:
            modes.append("cards")
        if "--photos" in sys.argv[2:]:
            modes.append("photos")
        for mode in modes:
            shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.FieldProbeActivity",
                  "--es", "mode", mode)
            pid = shell("pidof", PACKAGE)
            for _ in range(40):
                report = shell("logcat", "-d", "--pid=" + pid, "-s", "RNKitFields:I", "AndroidRuntime:E", "-v", "raw")
                if mode + " passed" in report.splitlines() or "FATAL EXCEPTION" in report:
                    break
                time.sleep(0.25)
            print(report)
            assert mode + " passed" in report.splitlines(), mode + " input failed"
            quiet(pid)
        sys.exit(0)
    if "--bindings" in sys.argv[2:]:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.BindingProbeActivity")
        pid = shell("pidof", PACKAGE)
        for _ in range(40):
            report = shell("logcat", "-d", "--pid=" + pid, "-s", "RnkitBinding:I", "AndroidRuntime:E", "-v", "raw")
            lines = report.splitlines()
            if {"PASS", "POSTED", "DRAWN", "FILTERED"} <= set(lines) or "FATAL EXCEPTION" in report:
                break
            time.sleep(0.5)
        print(report)
        assert "PASS" in lines, "generated bindings failed on the device"
        assert "SLIDER" in lines, "Material slider bridge was not checked"
        abi = next((s for s in lines if s.startswith("ABI types=")), "")
        assert abi.endswith("missing=0"), ("library signatures", abi)
        assert "posted" in lines and "POSTED" in lines, "the posted Rust callback did not run"
        assert "DRAWN" in lines, "Android did not draw the view that Rust extends"
        assert "FILTERED" in lines and "filtered=Hana,Nana" in lines, "the filter that Rust extends did not answer"
        assert "wrapped=" + PACKAGE in lines, "the interface of a class below ContextWrapper did not answer"
        quiet(pid)
        sys.exit(0)
    if "--probe" in sys.argv[2:]:
        shell("am", "start", "-S", "-W", "-n", PACKAGE + "/dev.rnkit.ProbeActivity")
        pid = shell("pidof", PACKAGE)
        for _ in range(60):
            report = shell("logcat", "-d", "--pid=" + pid, "-s", "RnkitProbe:I", "AndroidRuntime:E", "-v", "raw")
            if "PASS" in report.splitlines():
                assert "detached switch ignored, live switch OK" in report
                print(report)
                break
            time.sleep(0.5)
        else:
            raise RuntimeError(report or "No timing data received")
    old = shell("wm", "user-rotation").split()
    try:
        if "--shares" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                shares(mode)
        elif "--dialogs" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                dialogs(mode)
        elif "--ink" in sys.argv[2:]:
            for mode in ("rust",):
                ink(mode)
        elif "--orbit" in sys.argv[2:]:
            for mode in ("rust",):
                orbit(mode)
        elif "--predictive" in sys.argv[2:]:
            predictive()
        elif "--chapters" in sys.argv[2:]:
            for mode in ("rust",):
                chapters(mode)
        elif "--tints" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                tints(mode)
        elif "--adaptive" in sys.argv[2:]:
            for mode in ("rust",):
                adaptive(mode)
        elif "--regions" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                regions(mode)
        elif "--motion" in sys.argv[2:]:
            for mode in ("rust",):
                motion(mode)
        elif "--dock" in sys.argv[2:]:
            for mode in ("rust",):
                dock(mode)
        elif "--reveal" in sys.argv[2:]:
            for mode in ("rust",):
                reveal(mode)
        elif "--focus" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                focus(mode)
        elif "--profile" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                profile(mode)
        elif "--covers" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                covers(mode)
        elif "--swatches" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                swatches(mode)
        elif "--spacing" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                spacing(mode)
        elif "--work" in sys.argv[2:]:
            for mode in ("rust",):
                work(mode)
        elif "--reading" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                reading(mode)
        elif "--lookup" in sys.argv[2:]:
            for mode in ("rust",):
                lookup(mode)
        elif "--notes" in sys.argv[2:]:
            for mode in ("rust","direct","packed"):
                notes(mode)
        elif "--levels" in sys.argv[2:]:
            for mode in ("rust","direct","packed"):
                levels(mode)
        elif "--grid" in sys.argv[2:]:
            for mode in ("rust","direct","packed"):
                grid(mode,"grid")
            grid("rust","gallery")
        elif "--press" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                pressing(mode)
        elif "--scroll" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                scrolling(mode)
        elif "--layers" in sys.argv[2:]:
            for mode in ("rust", "direct", "packed"):
                layers(mode)
        elif "--burst" in sys.argv[2:]:
            burst()
        elif "--switches" in sys.argv[2:]:
            switches(False)
            switches(True)
        elif "--components" in sys.argv[2:]:
            components()
        else:
            for mode in ("direct", "packed", "rust", "made"):
                check(mode)
    finally:
        shell("wm", "user-rotation", *old)
