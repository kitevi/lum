# lum k1 Replaces lum shaping

## Status

Accepted. Supersedes ADR-0024 (shaping) and ADR-0033 (its tray icon), which are gone with the code they describe.

## Context

GeForce NOW lost about 2% of its packets at gigabit and none with the link forced to 100 Mb/s. ADR-0024 took that for a router that drops bursts when the link is faster than the line, and ruled damaged packets out because the port counted far too few. So `lum shaping on` forced 100 Mb/s, and shaped downloads to 90 Mbit/s to win back the latency that cost.

The loss was still there on another line behind another router. This time the port's counters were read during a stream, on a Latitude 5450 with an I219-LM (e1000e, Linux 7.3.9) at gigabit:

| Traffic | K1 | Arrived intact | Arrived damaged |
|---|---|---|---|
| Download at 914 Mb/s | on | 801,893 | 2 |
| GeForce NOW, 4 minutes | on | 715,974 | 2,449 (0.34%) |
| GeForce NOW, 8 minutes | off | 2,371,850 | 0 |

The loss GeForce NOW reports went from 0.7–0.9% every five minutes to 0.00%.

K1 is the port's idle power saving: between packets, the link between its MAC and its PHY sleeps. Intel has found that it loses packets on some systems, and that no workaround keeps it on for all of them, so the driver got a flag to switch it off ([3c7bf5af2196](https://github.com/torvalds/linux/commit/3c7bf5af2196087f394f9099b53e37569636b259)). Ubuntu has a report of it for this laptop model ([2106558](https://bugs.launchpad.net/bugs/2106558)).

That also explains what shaping got wrong. A download at full speed leaves K1 no pause to sleep in, and that is when `lum shaping test` read the counter; a stream pauses after every frame. At 100 Mb/s the driver waits longer before it stops the PHY's clock, which is probably why the loss went away there.

## Decision

- **`lum k1 off`, `on` and `status` replace `lum shaping`.** The group is named for what it switches (ADR-0034).
- **Off means at every boot too.** The driver forgets the flag at a reboot, so setting it alone would have to be repeated every day. `off` also writes a udev rule that sets it when the driver adds the port. `on` undoes both.
- **A udev rule.** It is one line, needs no service to enable, and runs when the driver adds the port, so once per boot. A NetworkManager hook would restart the port on every connect, and the driver has no module option for K1.
- **Every e1000e port.** They all get the same setting, so there is no port to name.
- **`status` shows the kernel's count of damaged packets**, which can be read during a stream and needs no download.
- **Linux only.** The driver, its flag and udev are Linux's.
- **No tray icon.** K1 is meant to stay off, so there is nothing to remind anyone of. The status tray is only `lum display off`'s again, on macOS (ADR-0022).

## Consequences

- With K1 off the processor cannot reach its deepest idle state, PC10, so the machine uses more power when idle. That is why Intel switched K1 back on by default for Meteor Lake in February 2026, with a longer wait before it sleeps. The packets above were damaged with that change in the kernel.
- Switching restarts the port, so the link is gone for a few seconds.
- `lum shaping` fails with exit 2, with no alias (ADR-0034). A reboot ends shaping that an older lum left on.
- Macs lose shaping, which had never been run on one.
- If packets get lost while the count stands still, the cause is further out, and lum has nothing for that any more.
- `signal-hook` and sysinfo's `network` feature are no longer needed.
