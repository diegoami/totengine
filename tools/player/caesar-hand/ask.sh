#!/bin/bash
# ask.sh SOCKET < code: runs the code in the game that serve.py keeps, and prints what it says
python3 -c "
import socket,sys
s=socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); s.sendall(sys.stdin.buffer.read()); s.shutdown(1)
while True:
    b=s.recv(65536)
    if not b: break
    sys.stdout.buffer.write(b)" "$1"
