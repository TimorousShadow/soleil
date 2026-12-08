# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x | Yes |

## Reporting a vulnerability

Please report security problems privately, not in a public issue:

1. Open the repository's [Security tab](https://github.com/TimorousShadow/soleil/security).
2. Choose **Report a vulnerability** and describe the problem, how to reproduce it and what an attacker could do.

You will get an answer within a week. Once a fix is released, the advisory is published with credit to you unless you prefer otherwise. If the problem also exists in Lune, it will be reported to the Lune maintainers privately as well.

## What counts

Scripts run by Soleil have the same access to your files, network and processes as any program you run, so a script being able to do those things is not a vulnerability. These are:

- Memory corruption, crashes or hangs caused by input data, for example a crafted JSON, YAML, TOML, compressed or Roblox file passed to a standard library.
- `luau.load` escaping the environment or options it was given.
- A standalone executable built with `soleil build` loading something other than the script it was built from.
- The `net` library accepting invalid TLS certificates, or a server built with `net.serve` exposing more than the handler returns.

## Keeping your own setup safe

- Only run scripts you trust, exactly as you would with any other program.
- Download Soleil only from this repository, and build it yourself if no release exists for your platform.
