# Ports

An [example extension](./extensions.md#example-extensions) that lists listening ports and the processes holding them, opens a web server's port in your browser, and lets you stop the process on demand. It doesn't ship with Dupin; install it from [`examples/extensions/port`](../../examples/extensions/port).

## Install it

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/port
```

Then turn on the extensions folder and **Ports** in Settings → Extensions, and type `port` <kbd>Space</kbd> followed by a port number, program name, PID, working folder name or `localhost`, such as `port 3000` or `port node`.

## What it does

- One row per listening port and process, showing the port, program name, PID and listening addresses as reported by `lsof` within the last 2 seconds. macOS restricts `lsof` to sockets owned by your own processes.
- <kbd>↩</kbd> opens a TCP port listening on a loopback or wildcard address at `http://localhost:<port>`, and copies the address of any other port. <kbd>→</kbd> or <kbd>⌘K</kbd> lists **Copy Address**, **Copy Port** and **Terminate** (which asks for confirmation). Before sending `SIGTERM`, the extension verifies that the PID still belongs to the listening program, and it never signals launchd or Dupin.
- The panel asks you to allow `lsof`, `ps` and `kill` the first time the extension would run each command. See the [package's README](../../examples/extensions/port/README.md) for each profile and how the extension is built.

When it was bundled, Ports included a **Show Process** action that opened Processes pre-filled with the PID. Because only bundled packages can enter another package's command, the example omits that action.
