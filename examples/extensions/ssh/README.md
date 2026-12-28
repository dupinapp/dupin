# SSH Aliases

Install this folder with `dupin ext install ./examples/extensions/ssh`. Allow read access to `~/.ssh/config`, type `ssh ` and press Return to copy an alias. For single labels starting with a letter and containing only letters, digits and internal hyphens (up to 63 characters), ⌘K also offers Connect via SSH. Confirm to pass the SSH URL to macOS via the optional `/usr/bin/open` profile. Your configured handler may connect and run SSH configuration directives. Only enable this for trusted aliases and a trusted handler.

Only literal, unquoted Host names up to 128 ASCII characters are listed. The example skips patterns, negations and quoted lines, ignores Include and Match rules and never resolves a host or runs SSH while listing. It reads the single config file (up to 256 KiB), so only grant access if you trust it with that file. The catalogue keeps up to 500 aliases for one minute.
