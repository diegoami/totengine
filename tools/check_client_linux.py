#!/usr/bin/env python3
"""Play the standalone client through real XTest input on a private Xvfb.

No original artwork is copied. CIVTOT_HOME optionally enables installed art.
Needs libX11, libXtst, Xvfb and the already built totdesktop executable.
"""
import ctypes as c
import os
import re
from pathlib import Path
import secrets
import select
import struct
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent

def bind(lib, name, result, *args):
    fn = getattr(lib, name)
    fn.restype, fn.argtypes = result, args
    return fn

def run():
    demo = os.environ.get("TOTENGINE_OPEN_DEMO") == "1"
    start_label = "Start open demo" if demo else "Start game (Original rules)"
    unit_choice = "Guards" if demo else "Warriors"
    with tempfile.TemporaryDirectory(prefix="tot-desktop-x11-") as folder:
        scratch = Path(folder)
        cookie = secrets.token_bytes(16)
        def field(data): return struct.pack(">H", len(data)) + data
        auth = scratch / "Xauthority"
        auth.write_bytes(struct.pack(">H", 65535) + field(b"") + field(b"") + field(b"MIT-MAGIC-COOKIE-1") + field(cookie))
        with (scratch / "xvfb.log").open("w") as log:
            server = subprocess.Popen(["Xvfb", "-displayfd", "1", "-screen", "0", "1400x1000x24", "-nolisten", "unix", "-listen", "tcp", "-nolisten", "inet6", "-auth", str(auth)], stdout=subprocess.PIPE, stderr=log, text=True)
            app = None
            display = None
            try:
                if not select.select([server.stdout], [], [], 10)[0]: raise RuntimeError("Xvfb startup timeout")
                number = server.stdout.readline().strip()
                if not number: raise RuntimeError((scratch / "xvfb.log").read_text()[-2000:])
                os.environ["XAUTHORITY"] = str(auth)
                address = "127.0.0.1:" + number
                x = c.CDLL("libX11.so.6")
                xt = c.CDLL("libXtst.so.6")
                ptr, ul, ui = c.c_void_p, c.c_ulong, c.c_uint
                open_display = bind(x, "XOpenDisplay", ptr, c.c_char_p)
                display = open_display(address.encode())
                if not display: raise RuntimeError("cannot open our Xvfb display")
                class Attributes(c.Structure):
                    _fields_=[("x",c.c_int),("y",c.c_int),("width",c.c_int),("height",c.c_int),("border_width",c.c_int),("depth",c.c_int),("visual",ptr),("root",ul),("klass",c.c_int),("bit_gravity",c.c_int),("win_gravity",c.c_int),("backing_store",c.c_int),("backing_planes",ul),("backing_pixel",ul),("save_under",c.c_int),("colormap",ul),("map_installed",c.c_int),("map_state",c.c_int),("all_event_masks",c.c_long),("your_event_mask",c.c_long),("do_not_propagate_mask",c.c_long),("override_redirect",c.c_int),("screen",ptr)]
                get_attributes=bind(x,"XGetWindowAttributes",c.c_int,ptr,ul,c.POINTER(Attributes))
                root = bind(x, "XDefaultRootWindow", ul, ptr)(display)
                query = bind(x, "XQueryTree", c.c_int, ptr, ul, c.POINTER(ul), c.POINTER(ul), c.POINTER(c.POINTER(ul)), c.POINTER(ui))
                fetch = bind(x, "XFetchName", c.c_int, ptr, ul, c.POINTER(c.c_char_p))
                free = bind(x, "XFree", c.c_int, ptr)
                sync = bind(x, "XSync", c.c_int, ptr, c.c_int)
                focus = bind(x, "XSetInputFocus", c.c_int, ptr, ul, c.c_int, ul)
                resize = bind(x, "XResizeWindow", c.c_int, ptr, ul, ui, ui)
                keysym = bind(x, "XStringToKeysym", ul, c.c_char_p)
                keycode = bind(x, "XKeysymToKeycode", c.c_ubyte, ptr, ul)
                fake = bind(xt, "XTestFakeKeyEvent", c.c_int, ptr, ui, c.c_int, ul)
                def key(name, down=True, up=True):
                    code = keycode(display, keysym(name.encode()))
                    if not code: raise RuntimeError("unmapped test key: " + name)
                    if down: fake(display, code, 1, 0)
                    if up: fake(display, code, 0, 0)
                    sync(display, 0)
                    time.sleep(.06)
                def write(text):
                    for char in text: key(char)
                env = dict(os.environ, DISPLAY=address, SDL_VIDEODRIVER="x11")
                work=Path(tempfile.mkdtemp(prefix="tot-client-linux-"))
                env["TOTENGINE_SAVES"]=str(work/"saves")
                env["TOTENGINE_CLIENT_TRACE"]=str(work/"trace.jsonl")
                app = subprocess.Popen([os.environ.get("TOTENGINE_CLIENT_BINARY", str(ROOT.parent / "target/debug/totdesktop"))], env=env)
                (work/"owned-processes.json").write_text(__import__("json").dumps({"app_pid":app.pid,"display_pid":server.pid,"authority":str(auth)}))
                window = None
                for _ in range(100):
                    owner, parent, children, count = ul(), ul(), c.POINTER(ul)(), ui()
                    query(display, root, c.byref(owner), c.byref(parent), c.byref(children), c.byref(count))
                    try:
                        for i in range(count.value):
                            name = c.c_char_p()
                            if fetch(display, children[i], c.byref(name)):
                                try:
                                    if name.value and b"ToT Engine" in name.value: window = children[i]
                                finally: free(name)
                    finally:
                        if children: free(children)
                    if window: break
                    if app.poll() is not None: raise RuntimeError("client exited before opening a window")
                    time.sleep(.05)
                if not window: raise RuntimeError("our SDL window did not open")
                for _ in range(200):
                    attributes=Attributes()
                    if get_attributes(display,window,c.byref(attributes)) and attributes.map_state==2:break
                    if app.poll() is not None:raise RuntimeError("client exited before its window mapped")
                    time.sleep(.05)
                else:raise RuntimeError("our client window never became viewable")
                focus(display, window, 2, 0); sync(display, 0); time.sleep(.3)
                import json
                def scene():
                    try: return json.loads((work/"trace.painted.json").read_text())
                    except (OSError,ValueError): return None
                def wait(predicate):
                    for _ in range(500):
                        value=scene()
                        if value and predicate(value): return value
                        if app.poll() is not None: raise RuntimeError("client exited during route")
                        time.sleep(.03)
                    raise RuntimeError("UI wait timed out: "+str(scene()))
                rawkey=key
                def key(name,down=True,up=True):
                    before=scene(); old=before["revision"] if before else -1
                    closing=before and any(d.get("text")=="Close client?" for d in before["draws"]) and name=="Return"
                    if name.startswith("Ctrl+"):
                        rawkey("Control_L",True,False)
                        rawkey(name[5:],down,up)
                        rawkey("Control_L",False,True)
                    elif name.startswith("Shift+"):
                        rawkey("Shift_L",True,False)
                        rawkey(name[6:],down,up)
                        rawkey("Shift_L",False,True)
                    else:rawkey(name,down,up)
                    if down and up and not closing: wait(lambda s:s["revision"]>old)
                def has(s,label):return any(d.get("text")==label for d in s["draws"])
                def turn_of(s):
                    return s.get('turn')
                def face(role):
                    # A specialist is a face in the citizens' strip: 1 an entertainer, 2 a tax collector, 3 a scientist.
                    names={f"face-{age}-{7+role}" for age in range(4)}|{f"citizen-{role}"}
                    for _ in range(40):
                        s=scene(); t=next(d for d in s["draws"] if d.get("kind")=="sprite" and d.get("sprite") in names)
                        # The one in focus has a gold line around it.
                        if any(d.get("kind")=="rect" and (d["x"],d["y"],d["color"])==(t["x"],t["y"],"#e8c85a") for d in s["draws"]):key("Return");return
                        key("Tab")
                    raise AssertionError(f"no focus on specialist {role}")
                def button(label):
                    # What the last key brought may still be on its way.
                    wait(lambda s:has(s,label))
                    for _ in range(30):
                        s=scene(); t=next(d for d in s["draws"] if d.get("text")==label)
                        # Focused chrome (#282, style::button): a gold hairline at the
                        # button corner and the select fill inset by one pixel.
                        rects=[(d["x"],d["y"],d["color"]) for d in s["draws"] if d.get("kind")=="rect"]
                        if (t["x"]-7,t["y"]-7,"#e8c85a") in rects and (t["x"]-6,t["y"]-6,"#6b7057") in rects:key("Return");return
                        key("Tab")
                    # Fine-type city keys centre their label, so the focus
                    # chrome probe above does not find them; activate by
                    # pointer, which is real input too.
                    s=scene()
                    t=next((d for d in s["draws"]
                            if d.get("kind")=="text" and d.get("text")==label),None)
                    if t is None:
                        raise RuntimeError("missing button: "+label)
                    click_at(t["x"]+3,t["y"]+4)
                    return
                motion=bind(xt,"XTestFakeMotionEvent",c.c_int,ptr,c.c_int,c.c_int,c.c_int,ul)
                mouse=bind(xt,"XTestFakeButtonEvent",c.c_int,ptr,ui,c.c_int,ul)
                translate=bind(x,"XTranslateCoordinates",c.c_int,ptr,ul,ul,c.c_int,c.c_int,c.POINTER(c.c_int),c.POINTER(c.c_int),c.POINTER(ul))
                def click_at(xpos,ypos,clicks=1):
                    old=scene()["revision"]
                    attr=Attributes();get_attributes(display,window,c.byref(attr))
                    # SDL scales the logical stage (1024 wide at 4:3, wider up
                    # to 1792 on a wide window) and centres it (#321/#337).
                    logical=min(1792,max(1024,int(attr.width*768/attr.height)))
                    scale=min(attr.width/logical,attr.height/768)
                    xx=c.c_int();yy=c.c_int();child=ul()
                    translate(display,window,root,0,0,c.byref(xx),c.byref(yy),c.byref(child))
                    motion(display,-1,xx.value+int((attr.width-logical*scale)/2+xpos*scale),yy.value+int((attr.height-768*scale)/2+ypos*scale),0)
                    for n in range(clicks):
                        mouse(display,1,1,0);mouse(display,1,0,0);sync(display,0)
                        if n+1<clicks:time.sleep(.07)
                    wait(lambda s:s["revision"]>old)
                def click_button(label):
                    t=next(d for d in scene()["draws"] if d.get("kind")=="text" and d.get("text")==label)
                    click_at(t["x"]+12,t["y"]+8)
                def choose_item(name):
                    # The list of production begins at what is built now: up from there first, then down.
                    for arrow in ("Up","Down"):
                        last=None
                        for _ in range(150):
                            now=next((d["text"] for d in scene()["draws"] if d.get("text","").startswith("●")),None)
                            if now and name in now:return
                            if now and now==last:break
                            last=now;key(arrow)
                    raise RuntimeError("not in the list: "+name)
                def open_city():
                    # A city just founded shows its window by itself.
                    if has(scene(),"Currently producing:"):return
                    # Decision 0009 / #439: the original's route is a
                    # double-click on the city's map tile.
                    def city_now():
                        return next((d for d in scene()["draws"]
                                     if d.get("kind")=="sprite" and d.get("sprite","").startswith("city-")),None)
                    city=city_now()
                    if city is None:key("c");city=city_now()
                    if city is None:raise RuntimeError("no own city sprite to open")
                    click_at(city["x"]+city["w"]/2,city["y"]+city["h"]*.6,2)
                    for _ in range(60):
                        if has(scene(),"Currently producing:"):return
                        time.sleep(.03)
                    s=scene()
                    raise RuntimeError("city did not open; city=%s status=%s texts=%s"%(
                        city,s.get("status"),
                        " | ".join(d.get("text","") for d in s["draws"] if d.get("kind")=="text" and d.get("y",0)<220)))
                def research():
                    if has(scene(),"Choose research"):
                        key("Down");key("Return");wait(lambda s:s["status"]=="research-set")
                def save_dialog(name):
                    write(name);wait(lambda s:s.get("entry") and s["entry"]["value"]==name);key("Return")
                wait(lambda s:s["phase"]=="Setup")
                knowledge=os.environ.get("TOTENGINE_KNOWLEDGE_PREFLIGHT")
                if knowledge:
                    click_button("Options");click_button("Open scenario (experimental)")
                    for _ in range(40):
                        if has(scene(),knowledge):break
                        key("Next")
                    click_button(knowledge)
                    begins=("Play alone [Enter]","Play together [Enter]")
                    wait(lambda s:any(has(s,b) for b in begins))
                    click_button(next(d["text"] for d in scene()["draws"] if d.get("text","").startswith("What is different here")))
                    text=""
                    for _ in range(20):
                        wait(lambda s:any(has(s,b) for b in (*begins,"Next [Enter]","Done [Enter]")))
                        if any(has(scene(),b) for b in begins):break
                        text+=" ".join(" ".join(d.get("text","") for d in scene()["draws"]).split())+" "
                        key("Return")
                    assert "begins with the map as they knew it" in text,text
                    assert "ToTEngine's own last screen" in text,text
                    key("Escape");key("Escape")
                    wait(lambda s:s["phase"]=="Setup")
                # What the first form asked for has its place behind Options.
                if not has(scene(),"Generated seed"):click_button("Options")
                click_button("Generated seed")
                for _ in range(len(scene()["entry"]["value"])): key("BackSpace")
                write("7")
                button(start_label)
                wait(lambda s:has(s,"Choose research"));button("Save game");save_dialog("research");research()
                key("F3");wait(lambda s:any(d.get("text","").startswith("Foreign Minister") for d in s["draws"]) and any(has(s,none) for none in ("No known contacts.","We have not yet made contact with other civilizations.")))
                key("Escape")
                key("b");wait(lambda s:has(s,"Name your city"));button("Save game");save_dialog("founding")
                wait(lambda s:has(s,"Name your city"));write("athenx");key("BackSpace");key("a");key("Return");wait(lambda s:s["status"]=="founded 0")
                # #439: the map has no city buttons; open the city tile.
                open_city();button("Choose production")
                choose_item(unit_choice)
                key("Return");wait(lambda s:s["status"]=="prod-set")
                # End the captured production budget before saving on the map.
                key("Escape");key("Ctrl+s");save_dialog("normal")
                for _ in range(10):
                    research();turn=turn_of(scene())
                    key("Ctrl+n")
                    if has(scene(),"End your turn with movable units?"):key("Return")
                    wait(lambda s:s["phase"]=="Human" and turn_of(s)==turn+1)
                research();key("Ctrl+s");save_dialog("tenrounds");wait(lambda s:s["status"]=="Game saved: tenrounds")
                def load(name):
                    key("Ctrl+l");save_dialog(name)
                load("research");research();key("b");button("Save game");save_dialog("researchnext")
                key("Escape");load("founding");write("athena");key("Return")
                open_city();button("Choose production")
                choose_item(unit_choice)
                key("Return");key("Escape");key("Ctrl+s");save_dialog("foundingnext")
                load("normal");key("Ctrl+n")
                if has(scene(),"End your turn with movable units?"):key("Return")
                wait(lambda s:s["phase"]=="Human" and turn_of(s)==2)
                research();key("Ctrl+s");save_dialog("normalnext")
                production=os.environ.get("TOTENGINE_PRODUCTION_FIXTURES")
                if production:
                    import json, shutil
                    production=Path(production)
                    for route in json.loads((production/"route.json").read_text()):
                        name="production"+route["name"]
                        shutil.copyfile(production/(route["name"]+"-before.cth"),work/"saves"/(name+".cth"))
                        load(name)
                        names={"ArrowDown":"Down","ArrowUp":"Up","Enter":"Return"}
                        for at,item in enumerate(route["inputs"]):
                            if item["type"]=="key":key(names.get(item["key"],item["key"]))
                            elif item["type"]=="click":
                                # A double click opens the city; after a load the map may stand elsewhere than it was recorded.
                                follows=route["inputs"][at+1:at+2]
                                if not (follows and follows[0]["type"]=="double_click"):click_at(item["x"],item["y"])
                            elif item["type"]=="double_click":open_city()
                            else:raise RuntimeError("unsupported production input")
                        key("Ctrl+s");save_dialog(name+"after")
                        assert (work/"saves"/(name+"after.cth")).read_bytes()==(production/(route["name"]+"-after.cth")).read_bytes(),name
                        load(name+"after")
                citizens=os.environ.get("TOTENGINE_CITIZENS_FIXTURES")
                if citizens:
                    import shutil
                    fixtures_root=Path(citizens)
                    shutil.copyfile(fixtures_root/"mature.cth",work/"saves/mature.cth")
                    meta=json.loads((fixtures_root/"route.json").read_text())
                    def compare(name,expected):
                        key("Ctrl+s");save_dialog(name)
                        assert (work/"saves"/(name+".cth")).read_bytes()==(fixtures_root/(expected+".cth")).read_bytes(),name
                    load("mature");open_city()
                    assert has(scene(),"Currently producing:")
                    assert any(d.get("text")=="Population 150,000" for d in scene()["draws"])
                    for _ in range(21):
                        if has(scene(),meta["worker_at"]):break
                        key("Right")
                    key("space");compare("cityentertainer","after-entertainer")
                    face(1);compare("citytax","after-tax")
                    face(2);compare("cityscience","after-science")
                    face(3);compare("citycycle","after-cycle")
                    button("Choose production");key("Down");key("Escape")
                    button("Arrange the workers");load("citycycle")
                    for _ in range(21):
                        if has(scene(),meta["worker_at"]):break
                        key("Right")
                    key("space");compare("cityresume","after-resume")
                    key("Escape");open_city()
                    navigation=os.environ.get("TOTENGINE_NAVIGATION_FIXTURE")
                    if navigation:
                        shutil.copyfile(navigation,work/"saves/navigation.cth");load("navigation")
                        first=next(d["text"] for d in scene()["draws"] if d.get("size")==20 and d.get("y")==96)
                        key("Next")
                        assert next(d["text"] for d in scene()["draws"] if d.get("size")==20 and d.get("y")==96)!=first
                        key("Prior");key("Ctrl+s");save_dialog("citynavigation")
                        assert (work/"saves/citynavigation.cth").read_bytes()==Path(navigation).read_bytes()
                    key("Escape")
                selection=os.environ.get("TOTENGINE_SELECTION_FIXTURES")
                if selection:
                    from check_client_selection import run_selection
                    get_image=bind(x,"XGetImage",ptr,ptr,ul,c.c_int,c.c_int,ui,ui,ul,c.c_int)
                    get_pixel=bind(x,"XGetPixel",ul,ptr,c.c_int,c.c_int)
                    destroy_image=bind(x,"XDestroyImage",c.c_int,ptr)
                    def pixel(xpos,ypos):
                        attr=Attributes();get_attributes(display,window,c.byref(attr));scale=min(attr.width/1024,attr.height/768)
                        image=get_image(display,window,int((attr.width-1024*scale)/2+xpos*scale),int((attr.height-768*scale)/2+ypos*scale),1,1,ul(-1).value,2)
                        if not image:raise RuntimeError("cannot read own unit pixel")
                        try:return '#'+format(get_pixel(image,0,0)&0xffffff,'06x')
                        finally:destroy_image(image)
                    def resize_window(w,h):resize(display,window,w,h);sync(display,0);time.sleep(.2)
                    run_selection(scene,key,click_at,save_dialog,load,work,selection,pixel,resize_window,wait)
                movement=os.environ.get("TOTENGINE_MOVEMENT_FIXTURES")
                if movement:
                    import shutil
                    movement=Path(movement);route=json.loads((movement/"route.json").read_text())
                    shutil.copyfile(movement/"before.cth",work/"saves/movement.cth")
                    def select_actor():
                        for _ in range(100):
                            if any(d.get("text","").endswith(" #"+str(route["actor"])) for d in scene()["draws"]):return
                            key("w")
                        raise RuntimeError("movement actor absent")
                    load("movement");select_actor()
                    if has(scene(),"Moving [V]"):key("v")
                    key("c");click_at(380,365);click_button("Activate unit "+str(route["actor"]))
                    if not has(scene(),"Moving [V]"):raise RuntimeError("Activate did not enter Moving")
                    get_image=bind(x,"XGetImage",ptr,ptr,ul,c.c_int,c.c_int,ui,ui,ul,c.c_int)
                    get_pixel=bind(x,"XGetPixel",ul,ptr,c.c_int,c.c_int)
                    destroy_image=bind(x,"XDestroyImage",c.c_int,ptr)
                    revision=scene()["revision"];pixels=set()
                    for _ in range(8):
                        attr=Attributes();get_attributes(display,window,c.byref(attr));scale=min(attr.width/1024,attr.height/768)
                        image=get_image(display,window,int((attr.width-1024*scale)/2+380*scale),int((attr.height-768*scale)/2+374*scale),1,1,ul(-1).value,2)
                        if not image:raise RuntimeError("cannot read own marker pixel")
                        try:pixels.add(get_pixel(image,0,0))
                        finally:destroy_image(image)
                        time.sleep(.12)
                    if len(pixels)<2:raise RuntimeError("native selection square did not blink")
                    if scene()["revision"]!=revision:raise RuntimeError("native blink generated input")
                    click_at(380+route["dx"]*32,390+route["dy"]*16)
                    if scene()["status"]!="moved":raise RuntimeError("mouse movement failed: "+scene()["status"])
                    key("Ctrl+s");save_dialog("movementafter")
                    expected=(movement/"after.cth").read_bytes()
                    if (work/"saves/movementafter.cth").read_bytes()!=expected:raise RuntimeError("mouse checkpoint differs")
                    digit={(-1,-1):"7",(0,-2):"8",(1,-1):"9",(-2,0):"4",(2,0):"6",(-1,1):"1",(0,2):"2",(1,1):"3"}[(route["dx"],route["dy"])]
                    for mode in ["on","off","arrows"]:
                        load("movement");select_actor()
                        if has(scene(),"Viewing [V]"):key("v")
                        # XTest uses the physical keypad keycode; toggling Num Lock
                        # exercises SDL keypad dispatch in both states.
                        state=c.c_uint()
                        bind(x,"XkbGetIndicatorState",c.c_int,ptr,ui,c.POINTER(ui))(display,0x100,c.byref(state))
                        if mode=="arrows":key({"4":"Left","6":"Right","8":"Up","2":"Down"}[digit])
                        else:
                            if bool(state.value&1)!=(mode=="on"):rawkey("Num_Lock")
                            key("KP_"+digit)
                        key("Ctrl+s");save_dialog("movementkeypad"+mode)
                        if (work/("saves/movementkeypad"+mode+".cth")).read_bytes()!=expected:raise RuntimeError("keypad checkpoint differs "+mode)
                fixtures=os.environ.get("TOTENGINE_ENCOUNTER_FIXTURES")
                if fixtures:
                    import shutil
                    for name,actor in [("battle",1),("capture",7)]:
                        shutil.copyfile(Path(fixtures)/("before-"+name+".cth"),work/"saves"/(name+".cth"))
                        load(name)
                        for _ in range(80):
                            if any(d.get("text","").endswith(" #"+str(actor)) for d in scene()["draws"]):break
                            key("w")
                        else:raise RuntimeError("combat actor absent")
                        if has(scene(),"Viewing [V]"):key("v")
                        key("8")
                        wait(lambda s:any(d.get("text","").startswith("Confirm ") and d["text"].endswith("?") for d in s["draws"]))
                        key("Escape");key("8");key("Return")
                        key("Ctrl+s");save_dialog(name+"after")
                        assert (work/"saves"/(name+"after.cth")).read_bytes()==(Path(fixtures)/("after-"+name+".cth")).read_bytes(),name
                peace=os.environ.get("TOTENGINE_PEACE_FIXTURES")
                if peace:
                    import shutil
                    for name, result in [("accept", "accepted"), ("refuse", "refused")]:
                        slot = "peace" + name
                        pending = slot + "pending"
                        shutil.copyfile(Path(peace) / ("peace-" + name + ".cth"), work / "saves" / (slot + ".cth"))
                        load(slot);research();key("F3");click_button("Offer Peace")
                        click_button("Review peace proposal");key("Escape");click_button("Review peace proposal")
                        click_button("Save game");save_dialog(pending)
                        for run in ["direct", "resumed"]:
                            if run == "resumed":
                                click_button("Load game");save_dialog(pending)
                            click_button("Send peace proposal")
                            wait(lambda s:any(d.get("text", "").startswith("The proposal was " + result + ".") for d in s["draws"]))
                            click_button("Save game");save_dialog(slot + run)
                        assert (work / "saves" / (slot + "direct.cth")).read_bytes() == (work / "saves" / (slot + "resumed.cth")).read_bytes()
                        click_button("Return to contacts");key("Escape")
                    load("normal")
                victory=os.environ.get("TOTENGINE_VICTORY_FIXTURES")
                if victory:
                    from check_victory_route import run_victory
                    run_victory(scene,key,save_dialog,load,wait,work,victory,click_button=click_button,research=research)
                government=os.environ.get("TOTENGINE_GOVERNMENT_FIXTURES")
                if government:
                    from check_government_route import run_government
                    run_government(scene,key,click_button,save_dialog,load,wait,work,government)
                reports=os.environ.get("TOTENGINE_REPORTS_FIXTURES")
                if reports:
                    from check_government_route import run_government
                    run_government(scene,key,click_button,save_dialog,load,wait,work,reports,start="repstart")
                pedia=os.environ.get("TOTENGINE_PEDIA_FIXTURES")
                if pedia:
                    from check_government_route import run_government
                    compact = os.environ.get("TOTENGINE_PEDIA_COMPACT") == "1"
                    if compact:
                        resize(display,window,960,720);sync(display,0);time.sleep(.3)
                        attr = Attributes()
                        assert get_attributes(display,window,c.byref(attr)) and (attr.width, attr.height) == (960, 720), "compact Civilopedia window size differs"
                    run_government(scene,key,click_button,save_dialog,load,wait,work,pedia,start="pedstart",start_title="Choose research")
                    if compact:
                        resize(display,window,1024,768);sync(display,0);time.sleep(.3)
                panels=os.environ.get("TOTENGINE_PANELS_FIXTURES")
                if panels:
                    from check_city_panels import run_panels
                    run_panels(scene,key,click_at,click_button,save_dialog,load,work,panels)
                city_open=os.environ.get("TOTENGINE_CITY_OPEN_FIXTURE")
                if city_open:
                    from check_city_open import run_city_open
                    run_city_open(scene,key,lambda x,y:click_at(x,y,2),save_dialog,load,wait,work,city_open)
                resize(display,window,1440,1000);sync(display,0);time.sleep(.3)
                focus(display,root,2,0);sync(display,0);time.sleep(.2);focus(display,window,2,0);sync(display,0);time.sleep(.2)
                # Layout B (#310): Close client lives in the Game menu; F10
                # opens it and Up wraps to its last entry.
                key("F10");key("Up");key("Return");key("Return")
                if app.wait(timeout=15)!=0:raise RuntimeError("client did not close cleanly")
                print(work)
            finally:
                if app and app.poll() is None:
                    app.terminate(); app.wait(timeout=10)
                if display: bind(x, "XCloseDisplay", c.c_int, c.c_void_p)(display)
                server.terminate(); server.wait(timeout=10)

if __name__ == "__main__": run()
