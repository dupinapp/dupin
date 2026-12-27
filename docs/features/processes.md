# Processes

An [example extension](./extensions.md#example-extensions) that lists running processes on your Mac, refreshes the list while you view it, and lets you stop a process on demand. It doesn't ship with Dupin; install it from [`examples/extensions/proc`](../../examples/extensions/proc).

## Install it

```sh
git clone https://github.com/dupinapp/dupin
dupin ext install ./dupin/examples/extensions/proc
```

Then turn on the extensions folder and **Processes** in Settings → Extensions, and type `proc` <kbd>Space</kbd> followed by a process name or PID, such as `proc node` or `proc 4242`.

## What it does

- One row per process showing its name, PID, user, command line, CPU usage, and memory usage, as `ps` reported them within the last 2 seconds. While the panel shows the list, Dupin refreshes it every 2 seconds, and typing never waits for that.
- <kbd>↩</kbd> opens a detail view with the full command line and working directory. <kbd>→</kbd> or <kbd>⌘K</kbd> lists **Copy PID**, **Reveal in Finder**, **Open Activity Monitor**, **Terminate** (`SIGTERM`), and **Force Quit** (`SIGKILL`). Both signals ask for confirmation first.
- **Terminate** and **Force Quit** appear only for your own processes, never for launchd or Dupin. Before sending a signal, the extension verifies that the PID still runs the program the row showed.
- The panel asks you to allow each command (`ps`, `lsof`, `kill`, `open`) the first time the extension would run it. See the [package's README](../../examples/extensions/proc/README.md) for each profile and how the extension is built.

When it was bundled, Processes included a **Show Open Ports** action that opened Ports pre-filled with the PID. Because only a bundled package may enter another package's command, the example omits that action.
