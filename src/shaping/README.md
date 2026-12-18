# Shaping Subcommand

`lum shaping` switches shaping of the wired connection on and off: `on` forces the link to 100 Mb/s and shapes downloads just under it, `off` puts both back. Linux and macOS only; on Windows every command refuses to run. Why it exists, game streaming over a router that drops bursts at gigabit, is in ADR-0024.

## CLI Shape

```sh
lum shaping on [--interface <name>] [[--] <command>...]
lum shaping off
lum shaping status
lum shaping test [--interface <name>] [--seconds <5-120>]
```

- `on` forces the link to 100 Mb/s and shapes downloads to 90 Mbit/s.
- `on <command>` also runs the command, then switches back when it exits, e.g. `lum shaping on flatpak run com.nvidia.geforcenow` or `lum shaping on open -W -a "GeForce NOW"`. The command runs as the user; only the switches use root. The `--` is optional: the first word that is not a flag starts the command. The command is looked up before anything changes, so a mistyped name does not cost a switch on and back off.
- With shaping already on, `on` leaves it as it is, and `--interface` naming another interface is an error: there is one `lumifb0` and one record, so `lum shaping off` comes first.
- `off` undoes whatever the last `on` recorded. Without a record it says so and changes nothing. It never takes the network down: off is the link back at its full speed, unshaped.
- `status` prints whether shaping is on, then each wired interface with its link and the receive errors it has counted since boot.
- `test` measures latency for 5 s idle and while downloading from three public test servers for `--seconds` (20 by default), and counts receive errors meanwhile. It needs no root and changes nothing.

## What Shaping Changes

| | Linux | macOS |
|---|---|---|
| 100 Mb/s | `ethtool -s <if> speed 100 duplex full autoneg on advertise 0x008` | `ifconfig <if> media 100baseTX mediaopt full-duplex` |
| Back | `ethtool -s <if> autoneg on` | `ifconfig <if> media autoselect` |
| Download shaping | the interface's ingress is redirected to the `lumifb0` IFB device, whose root qdisc is `cake bandwidth 90mbit besteffort ingress` | `dnctl` pipe 64242 (`bw 90Mbit/s queue 50`), fed by `dummynet in quick on <if> all pipe 64242` in the `com.apple/lum` pf anchor, with pf enabled through a `pfctl -E` reference |
| Removing it | delete the ingress qdisc and `lumifb0` | load an empty ruleset into the anchor, delete the pipe, `pfctl -X <token>` |

Everything in this table is runtime state, so a reboot also switches shaping off. That is why macOS uses `ifconfig` and not `networksetup -setMedia`, which saves the media in the network preferences.

- The 100 Mb/s mode keeps autonegotiation on and advertises only 100baseT/Full. Forcing the speed with autonegotiation off would make the router fall back to half duplex.
- Download shaping goes on after the link is back at 100 Mb/s: on macOS a link change can reload pf, which would drop an anchor loaded before it. A link that is not at 100 Mb/s within 15 s is an error, and lum switches back. Switching off removes download shaping first, so a failure part-way leaves a slow link. Either way a shaper never sits on a gigabit link.
- On Linux, switching off deletes the ingress qdisc before `lumifb0`. An interface that still redirects to a deleted `lumifb0` has everything it receives dropped by the kernel.
- `lumifb0` is a fixed name: `ifb4<if>` would exceed the 15-character limit for USB adapters, whose names are already 15 characters long (`enx` plus the MAC).
- macOS has no CAKE and its dummynet has no fq_codel, so the short 50-packet queue stands in for fair queueing. It keeps the router's queue empty all the same.
- lum never edits `/etc/pf.conf` or reloads the main ruleset, which VPN clients and other tools hook into. The stock `pf.conf` already evaluates `dummynet-anchor "com.apple/*"`. If someone removed that line, download shaping silently does nothing, and `lum shaping test` shows it.

## Choosing The Interface

Interface names are read fresh on every run, never stored as the identity: macOS numbers adapters in the order it first saw them, and a USB adapter on Linux is named after its MAC.

- Linux reads `/sys/class/net`: an interface is wired Ethernet when it has a `device` (physical), no `wireless` or `phy80211` (not Wi-Fi), and `type` 1 (Ethernet framing). `carrier` and `speed` give the link.
- macOS reads `ifconfig -a`: an interface is wired when its media names an Ethernet type such as `1000baseT`; Wi-Fi only shows `autoselect`. `status: active` is the link.
- With one wired link, that is the one. With several, the one carrying the default route (`/proc/net/route`, `route -n get default`), else lum stops and asks for `--interface`. Without a wired link lum stops: shaping is for wired connections only.

## Root

lum itself never runs as root. It runs each root command through `sudo`, after one `sudo -v` up front so the password prompt comes before anything changes. While a wrapped command runs, a thread refreshes sudo's cached credentials every minute (`sudo -n -v`), so switching back hours later does not stop at a prompt. sudo needs a terminal to ask for the password, so run `lum shaping` from one.

## Record And Recovery

`on` writes `shaping.json` in lum's state directory before changing anything: the interface name, its MAC, the start time and, on macOS, the pf token. `off` finds the interface again by MAC, so a renamed or replugged adapter is still found, undoes the changes and deletes the record.

- Only a wired interface can be the recorded one. A bridge, bond or VLAN on top of it has the same MAC and can sort first, and switching that off would leave the real interface redirecting to a deleted `lumifb0`. Where two wired interfaces share a MAC, as the two halves of a bond do, the recorded name decides.
- Whether shaping is still on comes from the system, not from the record: on Linux, `lumifb0` exists; on macOS, the recorded interface's media is set by hand. A reboot resets both, so `status` reports a leftover record as off.
- The next `on` undoes a leftover record in full first, as `off` does. A reboot is not the only way to get one: a lum killed while switching on, after the speed change and before download shaping, leaves the link forced with no `lumifb0` to show for it.
- If switching on fails part-way, lum switches back at once. If switching back fails, the record stays so `lum shaping off` can retry.

## Wrapped Commands

- Ctrl+C, SIGTERM and SIGHUP do not kill lum while it wraps a command. They set a flag, lum passes SIGTERM to the command, waits for it to exit and switches back. Ctrl+C from the terminal already reaches both. A command still running 10 s after the SIGTERM is killed, so one that ignores it cannot keep shaping on.
- lum exits with an error when the command exits unsuccessfully, unless lum was interrupted.
- If shaping was already on, the command just runs, and shaping stays on afterwards.
- Closing the terminal sends SIGHUP and leaves lum nowhere to print. `println!` panics then, which would end lum before it switches back, so everything that switches prints through `say!` and `say_err!`, which drop the line instead.
- After the terminal is gone, switching back usually fails: sudo keeps its cached credentials per terminal by default (`timestamp_type=tty`), so it has to ask for the password again and has no terminal to ask on. Shaping then stays on until `lum shaping off`.

## Tray

While shaping is on, a tray icon shows it (ADR-0033): a monitor whose screen is filled in blue, and the menu line `Shaping on for eth0 since 2026-11-12 20:00`. It is the status tray `lum display off` starts too; how it is hosted and drawn is in `src/tray/README.md`.

- `on` starts it as soon as shaping is on, newly or already, through `tray::status::show`, so a tray that was killed comes back with the next `lum shaping on`. It runs in a process group of its own, so Ctrl+C or a closed terminal does not take it down, and it leaves by itself a few seconds after `off`, a reboot or the end of a wrapped command has switched shaping off. `off` has nothing to do for it.
- The line comes from the same test as `status`: the record exists and the system agrees (`tray_line`). Looking for the record is cheap, and the tray does it on every 2-second watch; asking the system costs an `ifconfig -a` on macOS, so that part runs at most every 10 seconds. A tray that is already up for `lum display off` can therefore show the line up to 10 seconds late.
- The icon only reports. Switching back needs sudo, and sudo needs a terminal, which a tray item cannot give.
- Windows has no shaping, so no icon.

## Test Measurements

- Latency is the time of a TCP handshake with `1.1.1.1:443`, every 250 ms. A handshake needs no root, unlike macOS `ping` below one-second intervals, and the reply queues behind the download like any other packet. A probe without an answer within a second counts as lost.
- Load comes from three public 10 GB test files on separate hosts (two Hetzner, one OVH) for `--seconds`. Latency is probed under load after a 2 s ramp-up.
- The end of `--seconds` also bounds each download request, so a server that never answers or stalls cannot hold up the result. The download rate is the bytes received over `--seconds`.
- Bufferbloat grades the latency a full download adds: under 30 ms low, under 100 ms moderate, else high.
- Receive errors are the interface's receive error counter (via `sysinfo`), mostly packets damaged on the wire. Some drivers count each one twice. Under 0.1% is harmless for game streaming.
- On macOS it also points to `networkQuality -s`, Apple's own measurement.

## Tests

Parsers, interface choice, command lists and the tray's line are unit tested with fixtures, macOS ones included, so they run on Linux. `tests/shaping_cli.rs` covers the CLI surface without root or network.

`tests/shaping_switch_cli.rs` runs `lum shaping on`, bare and with a command, and `lum shaping off` end to end against a fake `sudo` script on `PATH` and a fake `/sys/class/net` (`$LUM_SHAPING_SYSFS`, a test hook). The fake sudo logs every command instead of running it, and the tests compare the log with the exact sequence lum must run. It also moves the fake link speed as ethtool would.

- `$LUM_SHAPING_LINK_TIMEOUT_MS` is a second test hook: it shortens the 15 s wait for the link, for the test of a link that never reaches 100 Mb/s.
- `$LUM_NO_STATUS_TRAY` is a third: it keeps `on` from starting the status tray, so the tests put no icon on the desk. `the_status_tray_leaves_at_once_when_nothing_is_on` runs the hidden `lum __status_tray` with nothing in force and expects it to return without a tray host.
- Two tests take the terminal away from a lum that is wrapping a command: they close its output pipes, so that printing fails as it does on a closed terminal, and send it SIGHUP. In one of them the fake sudo then refuses, as the real one does without a terminal.

On real hardware, switching needs root and a real link, so it is tested by hand:

```sh
lum shaping status
lum shaping test
lum shaping on      # a monitor icon with a blue screen appears; its menu reads "Shaping on for ..."
lum shaping test    # expect 100 Mb/s and low bufferbloat
lum shaping off     # the icon goes within a few seconds
```

The macOS path and the tray have not been run on real hardware yet.
