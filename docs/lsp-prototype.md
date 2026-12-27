# Try the ViLok language server

`vilok-lsp` checks the text in an editor without running the program. Build it from the repository root with Rust and Cargo.

```sh
cargo build --locked --bin vilok-lsp
```

In an editor with a configurable Language Server Protocol (LSP) client, use the absolute path to `target/debug/vilok-lsp` (`vilok-lsp.exe` on Windows) as the command for `*.vilok` files. Choose standard input and output (stdio) and leave the arguments empty. If you start it in a terminal, it waits for LSP messages.

## See an error appear and clear

Save this as `try_lsp.py` in the repository root and run `python3 try_lsp.py` (or `py -3 try_lsp.py` with the Windows Python launcher). The script opens `demo.vilok` in memory. You do not need an editor or a real `.vilok` file.

```python
import json
import os
from subprocess import PIPE, Popen

command = "target/debug/vilok-lsp" + (".exe" if os.name == "nt" else "")
server = Popen([command], stdin=PIPE, stdout=PIPE)
uri = "file:///demo.vilok"

def send(method, params=None, **fields):
    message = dict(jsonrpc="2.0", method=method, params=params, **fields)
    body = json.dumps(message).encode("utf-8")
    server.stdin.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    server.stdin.flush()

def receive():
    size = int(server.stdout.readline().split(b":")[1])
    server.stdout.readline()  # Blank line after the header
    print(server.stdout.read(size).decode("utf-8"))

send("initialize", {"processId": None, "rootUri": None, "capabilities": {}}, id=1)
receive()
send("initialized", {})
doc = dict(uri=uri, languageId="vilok", version=1, text="show missing_var")
send("textDocument/didOpen", {"textDocument": doc})
receive()
send("textDocument/didChange", {
    "textDocument": {"uri": uri, "version": 2},
    "contentChanges": [{"text": 'show "fixed"'}],
})
receive()
send("textDocument/didClose", {"textDocument": {"uri": uri}})
receive()
send("shutdown", id=2)
receive()
send("exit")
raise SystemExit(server.wait())
```

Look for three `textDocument/publishDiagnostics` messages between the `initialize` and `shutdown` replies.

1. Opening the document with `show missing_var` reports that `missing_var` might have no value on line 1.
2. Replacing the whole document with `show "fixed"` clears the error (`"diagnostics":[]`).
3. Closing the document sends an empty list again.

## Protocol and limits

- Send UTF-8 JSON-RPC messages with a `Content-Length` header in bytes. Use integer IDs for requests. After `initialize` returns `textDocumentSync: 1` (full sync), send `initialized`.
- Send the full text on every change. Only the last `contentChanges` entry is checked. Errors span a whole line, with zero-based line numbers and UTF-16 character offsets.
- Keep message bodies within 2 MiB and documents within 1 MiB. A larger message stops the server. A larger document in a valid message produces a diagnostic.
- Keep up to 64 documents open. Beyond that, `didOpen` still checks new documents but does not store them.
- Wait for the `null` reply to `shutdown` before sending `exit`. Sending `exit` without `shutdown` returns status 1.

The prototype ignores methods outside this example, including completion and hover.

See the [server and its tests](../src/bin/vilok-lsp.rs) or the separate [native/WASM parity guide](parity-testing.md).
