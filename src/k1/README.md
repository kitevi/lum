# K1 Subcommand

`lum k1` switches K1 off, now and at every boot, and back on. K1 is a power saving of Intel's built-in network ports that makes some of them damage the packets they receive. Linux only; elsewhere it refuses to run. How it was found, and why this replaced `lum shaping`, is in [`CONTEXT.md`](../../CONTEXT.md).

## CLI Shape

```sh
lum k1 status # K1 now and at boot, and how many packets arrived damaged
lum k1 off    # off, now and at every boot
lum k1 on     # back on, and no longer switched off at boot
```

`off` and `on` run what needs root through `sudo`, which asks for the password, so run them from a terminal. What is already right is left alone, so a second `off` asks for nothing.

## What It Changes

- **The port.** The e1000e driver has a private flag for K1, set with `ethtool --set-priv-flags <port> disable-k1 on`. It reads the other way round: the flag on is K1 off. The driver restarts the port to apply it, so the link is gone for a few seconds.
- **Every boot.** The driver starts with the flag at its own default, so `off` also writes `/etc/udev/rules.d/81-e1000e-disable-k1.rules`: one rule that sets the flag when the driver adds a port. `on` deletes the file. The rule names `ethtool` by the path it had when the rule was written.
- **Which ports.** Every port on the e1000e driver, so there is none to name. Without one, or with a driver too old to have the flag, `off` and `on` fail and `status` says `K1: unavailable`.

## Status

- `K1` is `on` while any port has it on.
- `At boot` is `off` while the rule is there, and `driver default` otherwise. That default has changed from one kernel to another, so it is not guessed at.
- Then a line for each port with the kernel's own counts: the packets that arrived damaged (`rx_crc_errors`) and intact (`rx_packets`). They only ever grow, so look at them twice, during a game or a call: with K1 off the damaged ones should stand still. If they don't, K1 is not the cause; try another cable or another port on the router.

## Tests

`tests/k1_cli.rs` runs the command against a fake root directory (`$LUM_K1_ROOT`), `ethtool` and `sudo`, so it changes nothing on the machine.

On a Latitude 5450 with an I219-LM, `lum k1 status` and the `ethtool` call that `off` makes have been run by hand. The rule passes `udevadm verify`, and `udevadm test --action=add` queues the right command for that port. It has not been through a reboot yet.
