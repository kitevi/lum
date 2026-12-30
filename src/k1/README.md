# K1 Setup Item

`lum setup install disable-k1` switches K1 off, now and at every boot; `lum setup uninstall disable-k1` turns it back on and removes the boot rule. K1 is a power saving of Intel's built-in network ports that makes some of them damage the packets they receive. Linux only; elsewhere it is listed `unavailable` and commands fail with the reason. How it was found, and why this replaced `lum shaping`, is in [`CONTEXT.md`](../../CONTEXT.md).

## CLI Shape

```sh
lum setup status disable-k1    # state, K1 now and at boot, counters, and what install would change
lum setup install disable-k1   # off, now and at every boot
lum setup update disable-k1    # finish a partial install
lum setup uninstall disable-k1 # back on, and no longer switched off at boot
```

These are the shared [`lum setup`](../items/README.md) commands. `install`, `update` and `uninstall` show what they would do and ask `Apply disable-k1? [y/N]` or `Uninstall disable-k1? [y/N]` before changing anything. `--yes` skips the question; without a terminal the command fails before changing anything unless `--yes` is given. `--dry-run` shows the plan without asking.

`install`, `update` and `uninstall` run what needs root through `sudo`, which asks for the password, so run them from a terminal. What is already right is left alone, so a second `install` asks for nothing.

## What It Changes

- **The port.** The e1000e driver has a private flag for K1, set with `ethtool --set-priv-flags <port> disable-k1 on`. It reads the other way round: the flag on is K1 off. The driver restarts the port to apply it, so the link is gone for a few seconds.
- **Every boot.** The driver starts with the flag at its own default, so `install` also writes `/etc/udev/rules.d/81-e1000e-disable-k1.rules`: one rule that sets the flag when the driver adds a port. `uninstall` deletes the file. The rule names `ethtool` by the path it had when the rule was written.
- **Which ports.** Every port on the e1000e driver, so there is none to name. Without one, or with a driver too old to have the flag, `state` is `unavailable`, `install`, `update` and `uninstall` fail before changing anything, and `status` says why.

An item is `installed` when every port has K1 off and the boot rule runs lum's rule line (comments and blank lines are ignored); `outdated` when only some of that is true, so `update` finishes it; and `not installed` when none of it is.

## Status

`lum setup status disable-k1` prints the state and these details:

- `K1` is `on` while any port has it on.
- `At boot` is `off` while the rule is there, and `driver default` otherwise. That default has changed from one kernel to another, so it is not guessed at.
- Then a line for each port with the kernel's own counts: the packets that arrived damaged (`rx_crc_errors`) and intact (`rx_packets`). They only ever grow, so look at them twice, during a game or a call: with K1 off the damaged ones should stand still. If they don't, K1 is not the cause; try another cable or another port on the router.

## Tests

`tests/k1_cli.rs` runs the setup item against a fake root directory (`$LUM_K1_ROOT`), `ethtool` and `sudo`, so it changes nothing on the machine.

On a Latitude 5450 with an I219-LM, `lum setup status disable-k1` and the `ethtool` call that `install disable-k1` makes have been run by hand. The rule passes `udevadm verify`, and `udevadm test --action=add` queues the right command for that port. It has not been through a reboot yet.
