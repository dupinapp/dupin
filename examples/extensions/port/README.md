# Ports

Lists the ports your processes listen on, opens a web server's port in the browser, and stops the process holding one.

| Keyword   | `port`                                          |
| --------- | ----------------------------------------------- |
| Command   | `port`                                          |
| Installed | No: an example; see its user docs to install it |
| User docs | [Ports](../../../docs/features/ports.md)        |

## How it's built

Search by process, PID, port, or `localhost`. For the first 100 distinct local listener PIDs in port order, the working folder name is also searchable. This is a hint, since a process can change folders. Dupin receives full working paths, but only shows the final component. Denying this lookup leaves port search available.

- **`items()`**: runs `lsof` for sockets and optionally once more for working folders, parses its `-F` output into one row per port and process, and answers with a `ttl` of 2 seconds, so Dupin refreshes it in the background while the panel shows it and typing never waits.
- **Actions:** **Open in Browser** (loopback or wildcard TCP only, assuming HTTP), **Copy Address** and **Copy Port** are plain actions. Copy Address uses the first reported address for network-only bindings. **Terminate** asks to `confirm`, checks with `identify` that the executable name still matches exactly (`lsof` cuts a name at 31 characters, so a name of that length also matches one that starts with it), signals it, and calls `items.invalidate()`.
- **Capabilities:** `exec`, each run without a shell:

  | Profile       | Runs                                                        | Why                                                                                       |
  | ------------- | ----------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
  | `sockets`     | `/usr/sbin/lsof -nP +c 0 -iTCP -sTCP:LISTEN -iUDP -F cnPpu` | The listening sockets. `background`, so `items()` may run it, with up to 1 MiB of output. |
  | `directories` | `/usr/sbin/lsof -nP -a -p {pids} -d cwd -Fn0`               | Working folders of local listeners only, in the background.                               |
  | `identify`    | `/bin/ps -o comm= -p {pid}`                                 | What a PID runs now, before a signal is sent to it.                                       |
  | `terminate`   | `/bin/kill -TERM {pid}`                                     | **Terminate**.                                                                            |

## Files

| Path              | What                                                                    |
| ----------------- | ----------------------------------------------------------------------- |
| `package.json`    | The manifest and its exec profiles.                                     |
| `main.ts`         | The `lsof` parser, `items` and the actions.                             |
| `fixtures/*.json` | The list, bindings, nothing listening, opening, copying, and Terminate. |

## Test it

```sh
dupin ext test examples/extensions/port
dupin ext render examples/extensions/port examples/extensions/port/fixtures/list.json list.png
```

Each fixture answers the profiles from `replies.exec` with recorded `lsof` and `ps` output, so nothing runs; `empty.json` has `lsof` exit 1, as it does with no socket.
