"""Control mínimo de un display X (Xvfb) para manejar la demo: teclas, clics y capturas.
Uso: xctl.py key <keysym>[+<keysym>...] | type <texto> | click <x> <y> [dbl] | scroll <x> <y> <n> | shot <png> | wins
"""
import os, subprocess, sys, time
from Xlib import X, XK, display
from Xlib.ext import xtest

d = display.Display(os.environ.get("DISPLAY", ":99"))

def key(combo):
    codes = [d.keysym_to_keycode(XK.string_to_keysym(k)) for k in combo.split("+")]
    for c in codes: xtest.fake_input(d, X.KeyPress, c)
    for c in reversed(codes): xtest.fake_input(d, X.KeyRelease, c)
    d.sync(); time.sleep(0.15)

def type_text(s):
    for ch in s:
        ks = XK.string_to_keysym({" ": "space", ",": "comma", ".": "period", "-": "minus",
                                   "/": "slash", ":": "colon"}.get(ch, ch))
        c = d.keysym_to_keycode(ks)
        shift = ch.isupper() or ch == ":"
        if shift: xtest.fake_input(d, X.KeyPress, d.keysym_to_keycode(XK.XK_Shift_L))
        xtest.fake_input(d, X.KeyPress, c); xtest.fake_input(d, X.KeyRelease, c)
        if shift: xtest.fake_input(d, X.KeyRelease, d.keysym_to_keycode(XK.XK_Shift_L))
        d.sync(); time.sleep(0.03)

def click(x, y, dbl=False):
    xtest.fake_input(d, X.MotionNotify, x=x, y=y); d.sync(); time.sleep(0.1)
    for _ in range(2 if dbl else 1):
        xtest.fake_input(d, X.ButtonPress, 1); d.sync(); time.sleep(0.08)
        xtest.fake_input(d, X.ButtonRelease, 1); d.sync()
        time.sleep(0.08)
    time.sleep(0.3)

def scroll(x, y, n):
    """Rueda del ratón en (x, y): n > 0 baja, n < 0 sube."""
    xtest.fake_input(d, X.MotionNotify, x=x, y=y); d.sync(); time.sleep(0.1)
    boton = 5 if n > 0 else 4
    for _ in range(abs(n)):
        xtest.fake_input(d, X.ButtonPress, boton); xtest.fake_input(d, X.ButtonRelease, boton); d.sync()
        time.sleep(0.03)
    time.sleep(0.3)

def wins():
    def walk(w, depth=0):
        for c in w.query_tree().children:
            name = c.get_wm_name()
            attrs = c.get_attributes()
            if name and attrs.map_state == X.IsViewable:
                g = c.get_geometry()
                print(f"{c.id:#x} {g.x},{g.y} {g.width}x{g.height} {name}")
            walk(c, depth + 1)
    walk(d.screen().root)

cmd = sys.argv[1]
if cmd == "key": key(sys.argv[2])
elif cmd == "type": type_text(sys.argv[2])
elif cmd == "click": click(int(sys.argv[2]), int(sys.argv[3]), len(sys.argv) > 4)
elif cmd == "scroll": scroll(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]))
elif cmd == "shot": subprocess.run(["import", "-display", os.environ.get("DISPLAY", ":99"), "-window", "root", sys.argv[2]], check=True)
elif cmd == "wins": wins()
