"""serve.py SEED SOCKET: Caesar's game stays up; each call of ask.sh runs a piece of Python with `p`, the seat."""
import contextlib, io, json, os, socket, sys, traceback
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import caesar as war
seed, path = int(sys.argv[1]), os.path.abspath(sys.argv[2])
os.makedirs(os.path.join(HERE, 'sv'), exist_ok=True)
os.chdir(HERE)
p = war.Caesar('Scenario/Caesar/Caesar.scn', 6, seed)
if os.path.exists(path):
    os.unlink(path)
s = socket.socket(socket.AF_UNIX)
s.bind(path)
s.listen()
env = {"p": p, "war": war, "os": os, "json": json}
while True:
    c, _ = s.accept()
    with c, c.makefile('r') as f:
        text, out = f.read(), io.StringIO()
        if text.strip() == 'quit':
            break
        with contextlib.redirect_stdout(out):
            try:
                exec(text, env)
            except Exception:
                traceback.print_exc(file=out)
        c.sendall(out.getvalue().encode())
