"""Waits up to SECONDS for the shell's probe extension to answer and the shell to finish starting, then hides the
overview, prints what the shell reports and takes a screenshot of the whole stage into PNG. Exit 1 when the extension
never answers. usage: waitshell.py SECONDS PNG"""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import shellio as sh

end = time.monotonic() + float(sys.argv[1])
ping = None
while time.monotonic() < end:
    ping = sh.available()
    if ping is not None and json.loads(ping).get('starting_up') is False:
        break
    time.sleep(0.5)
print('ping', ping)
if ping is None:
    sys.exit(1)
print('overview hide', sh.eval_js('Main.overview.hide(); return Main.overview.visible;'))
time.sleep(1.5)
print('overview', sh.eval_js('return Main.overview.visible;'))
print('windows', json.dumps(sh.windows()))
try:
    print('screenshot', sh.shot_screen(os.path.abspath(sys.argv[2])))
except Exception as ex:
    print('screenshot ERROR', ex)
