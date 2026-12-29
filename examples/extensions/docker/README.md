# Docker Containers

Install with `dupin ext install ./examples/extensions/docker`. Choose a trusted Docker CLI for each profile you allow: **list**, **start** and **stop**. All use the local `/var/run/docker.sock` socket. Other contexts and socket paths are unsupported.

Type `docker ` to find a container by name or ID. Return copies its full ID. Use ⌘K and confirm to start a created or exited container or stop a running one. Starting runs the container's configured workload. Stopping can interrupt work. Leave **start** or **stop** unapproved to withhold that action.

Only listing can run in the background. Its fixed manifest template requests ID, name and state only, with no runtime format input. Listing output is capped at 256 KiB and truncated output fails instead of returning partial rows. The catalogue holds up to 500 entries for five seconds. Each action passes a full 64-digit hexadecimal ID, so reusing a name does not redirect the action.
