# What is this

This is a very very simple program that quickly allows to properly bind long
presses in [hyprland] with an expected behaviour (e.g. when long press triggers,
short press doesn't). If there is a better way to do that I have not found it.

# Compilation

```
$ cargo build --release
```

or

```
$ cargo install --path .
```

The latter will install into `$HOME/.cargo/bin`. Put it wherever you like, just
make sure it's in `PATH`.

# Quick usage

Bind exactly as follows:

```
bindt = $mainMod, G, exec, hyprlong group
bindto = $mainMod, G, exec, hyprlong group hyprctl dispatch lockactivegroup toggle
bindtr = $mainMod, G, exec, hyprlong group hyprctl dispatch togglegroup

bindt = $mainMod, R, exec, hyprlong run
bindto = $mainMod, R, exec, hyprlong run hyprland-run
bindtr = $mainMod, R, exec, hyprlong run hyprlauncher
```

The first param (`group` or `run` in this case) has to be the same within one
binding block and different between all others.

In the first block on long press `hyprctl dispatch lockactivegroup toggle` will
get executed. On short `hyprctl dispatch togglegroup`. If long press triggered,
the short one won't.

# Description

The first param is a filename that will be used to mark the specific keybind. It
will be created in `$HOME/.cache/hyprlong/`.

On press (`bindt`) without any additional param (apart from the filename) the
tool will simply create the file. For `bindo` and `bindr` if there are params
after the file it will check for the existence of that file. If it's not there it
will do nothing. If it's there it will remove it and launch the command with its
parameters (all arguments after the file).

So short press creates a file.

If the release will be quick (below `repeat_delay`) long press simply won't
trigger, short press `bindtr` will execute and remove the file.

If the shortcut will be held for longer than `repeat_delay` long press will
trigger, execute the command and remove the file. When the shortcut is released,
the release trigger will do nothing as the file is not there anymore.

Yes, this is prone to races, but in practice when you intend for a long press
you'll hold the shortcut till the long press triggers and at this point the race
won't happen.

Also multiple bindings for each are allowed using hyprctl's `--batch`:

```
bindt = $mainMod, G, exec, hyprlong group
bindto = $mainMod, G, exec, hyprlong group hyprctl --batch "dispatch lockactivegroup toggle ; dispatch denywindowfromgroup toggle"
bindtr = $mainMod, G, exec, hyprlong group hyprctl dispatch togglegroup
```

# Idea

The idea comes from [this comment].

This exact idea didn't work that well as you had to release the key for long
press to trigger which was unintuitive. But combining the idea with `bindo`
(that was made in that PR) works well.

Also, the readme is longer than the code... But it's the idea that counts ;-)



<!----------------------------------------------------------------------------->

[hyprland]: https://hypr.land/
[this comment]: https://github.com/hyprwm/Hyprland/pull/8302#issuecomment-2468501721
