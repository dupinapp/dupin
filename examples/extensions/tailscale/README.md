# Tailscale Devices

Install with `dupin ext install ./examples/extensions/tailscale`. Pick the trusted Tailscale CLI for the devices profile. Type `tailscale ` and press Return to copy a peer's DNS name or, if absent, its Tailscale IPv4 address.

For peers with an address in `100.64.0.0/10`, ⌘K offers Copy Tailscale IP and Connect via SSH. Confirm to pass the numeric SSH URL to the configured macOS handler via the optional `/usr/bin/open` profile. Use a trusted handler. Opening a URL does not establish whether SSH succeeded.

The listing reads `tailscale status --json` from the local daemon. The reply can include account and network metadata. Only known peers with plain DNS names up to 128 characters or a Tailscale IPv4 address appear. Online peers are listed first, and the list is kept for 30 seconds. Listing never probes peers.

## Limits

- The list holds 500 devices. In a larger tailnet, online devices are kept before the rest, and the others are left out.
- A status report over 1 MiB is refused, so the list shows an error instead of part of the tailnet.
