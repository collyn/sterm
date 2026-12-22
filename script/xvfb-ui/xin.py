import sys
from Xlib import X, display
from Xlib.ext import xtest
d=display.Display(":99")
def move(x,y):
    d.screen().root.warp_pointer(x,y); d.sync()
def click(x,y):
    move(x,y)
    xtest.fake_input(d,X.ButtonPress,1); d.sync()
    xtest.fake_input(d,X.ButtonRelease,1); d.sync()
cmd=sys.argv[1]; a=list(map(int,sys.argv[2:]))
{"move":move,"click":click}[cmd](*a)
