# Shaping Is Switched On Demand

## Status

Accepted

## Context

On the line this was built for, GeForce NOW's network test reported about 2% packet loss at gigabit. The loss did not depend on the route (a VPN to another country gave the same) or on the stream bitrate (a 50 Mb/s cap gave the same), and CRC errors on the cable were far too rare to explain it. Forcing the link to 100 Mb/s brought the loss to 0%: with the link slower than the line, the router queues bursts that it otherwise drops. The same queue then fills during any large download, adding 250–400 ms of latency, so 100 Mb/s alone trades loss for lag.

Permanent fixes were rejected:

- A NetworkManager profile and dispatcher hook pinned at 100 Mb/s: Linux only, and every download is capped at 100 Mb/s all the time.
- A router running SQM between the ISP router and the computers: extra hardware.

The same cable is used by a Linux PC and a Mac.

## Decision

`lum shaping on` switches shaping on when it is wanted, `lum shaping off` switches it off, and `lum shaping on <command>` does both around a command such as the GeForce NOW client.

- **Named for what it does.** Game streaming is why this exists, not what it does, so the commands are `on` and `off`, as in `lum display`, and the state is called shaping: the link forced to 100 Mb/s and downloads shaped just under it. The first names, `lum net game` and `lum net normal`, named the use instead. The group is named for the state too, `lum shaping`: it was `lum net` at first, which named the whole network for something that switches one link, and made `lum net off` read as taking the network down.
- **100 Mb/s with autonegotiation still on.** Linux advertises only 100baseT/Full with ethtool. macOS sets the media with `ifconfig`. Forcing the speed with autonegotiation off would leave the router at half duplex.
- **Downloads are shaped to 90 Mbit/s on the computer**, so the queue builds where a shaper keeps it short. Linux redirects ingress to an IFB device running CAKE. macOS has no CAKE: a dummynet pipe with a 50-packet queue does the same main job, without per-flow fairness.
- **The network changes are runtime state only.** Nothing touches persistent network configuration (`networksetup -setMedia`, NetworkManager profiles, `/etc/pf.conf`), so a reboot always restores the network. On macOS the pipe rule goes into the `com.apple/lum` anchor that the stock `pf.conf` already evaluates, and pf is enabled through a `pfctl -E` reference released with `-X`. The main ruleset, which VPN clients hook into, is never reloaded.
- **Root through sudo, per command.** lum stays unprivileged and runs only the switching commands through `sudo`, with credentials refreshed while a wrapped command runs.
- **A record names what changed.** `shaping.json` holds the interface name and MAC before anything changes, so `off` undoes it after a rename or replug, from another terminal, or after a crash. Whether shaping is still on is read from the system, so a record left behind by a reboot reads as off.
- **`lum shaping test` measures instead of guessing.** It times TCP handshakes idle and under a three-server download and reads the interface's receive errors. The handshakes need no root on either system, unlike sub-second `ping` on macOS.
- **A tray icon shows it** while it is on: `lum shaping on` starts the status tray (ADR-0033), which leaves once shaping is off.

## Consequences

- Shaping is opt-in per session. Downloads run at full speed otherwise.
- `signal-hook` becomes a direct dependency on Unix so Ctrl+C, SIGTERM and SIGHUP cannot kill lum before it switches back. It was already in the tree through `shared_child`, so nothing new is downloaded.
- sysinfo's `network` feature supplies interface counters on both systems.
- Download shaping on macOS depends on the stock `dummynet-anchor "com.apple/*"` line. Without it, it silently does nothing, and `lum shaping test` is how to notice.
- If the terminal closes while a wrapped command runs, shaping usually stays on until `lum shaping off`: sudo keeps its cached credentials per terminal by default, so switching back would have to ask for the password and has no terminal to ask on.
- The macOS path has not been run on real hardware.
