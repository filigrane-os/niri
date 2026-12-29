# niri for Filigrane

This fork carries six patches on top of the niri release that Void Linux ships. It is built as the `fili-niri` package
of [Filigrane](https://github.com/filigrane-os/filigrane) (`distro/niri/`), which replaces Void's `niri` package.
It is not a general-purpose fork. The CRTC patch exists only until niri fixes the bug below; the gap-resize patch is a
Filigrane feature that stays, and the virtual-output patch stays until niri merges its upstream pull request.

## The bug

On GPUs with few CRTCs (three on Intel Ice Lake, e.g. the T2 MacBooks), a laptop panel turned off by niri
(`output "eDP-1" { off }` or `niri msg output eDP-1 off`) keeps its CRTC reserved, because the kernel still reports
it as connected. The third monitor of a DP-MST dock then gets no CRTC and is silently ignored: it shows a copy of
another monitor until niri is restarted. Upstream issue: [niri-wm/niri#2691](https://github.com/niri-wm/niri/issues/2691).

## The patches

### Gap resize

A left click on the gap right of or below a tiled window starts an interactive resize of that window, like Mod+right
click on its border. Over a gap the pointer shows the double-arrow resize cursor and a discreet line in the accent
colour (the `border` active colour) is drawn in the middle of the gap, a quarter of the window long.

### CRTC lending

Branch `filigrane`, one commit on top of the release tag (see its message). The CRTC of a connector that niri keeps
off is lent to a connected connector that has none; it also includes the fix of Smithay/smithay#2076 for niri
releases that predate it.

The patch was written with the help of an AI assistant and tested on a T2 MacBook with a three-monitor dock. It is
not proposed upstream: niri's [CONTRIBUTING.md](CONTRIBUTING.md) does not accept LLM-written code.

### Virtual outputs

Upstream pull request [niri-wm/niri#3800](https://github.com/niri-wm/niri/pull/3800) by willybarret, ported onto the
release tag (conflicts resolved, `max_bpc` and the winit GBM device dropped because v26.04 lacks them). It adds
`niri msg create-virtual-output` / `remove-virtual-output` and the `create-virtual` flag of an `output` block; see
[docs/wiki/Virtual-Outputs.md](docs/wiki/Virtual-Outputs.md). Filigrane uses it for `fili-sidecar` (a tablet or a
laptop as an extended display). Drop the commit once the pull request is merged in a niri release.

### Memory with the monitors off

niri uploads the buffer of each commit to the GPU at once (early import), and only a render flushes these uploads. With
the monitors off nothing is rendered, while windows still get a frame callback every second: the driver kept a copy of
every frame (27 MB/s measured with four terminals and three bars, 37 GB in half an hour) until the monitors were on
again. The patch skips the early import while the monitors are off; the next render imports what is missing.

That covers the import at commit. A DMA-BUF is also imported when a client creates it, and that texture stays in the
renderer cache until a render cleans it. The upstream fix of
[niri-wm/niri#3295](https://github.com/niri-wm/niri/issues/3295) (a5920c9c, after v26.04) cleans the cache every second;
it is ported here, through the primary renderer because the Smithay of v26.04 has no `GpuManager::cleanup_texture_cache`.
Drop the port with the next niri release, and measure without the early import patch: drop it too if the memory stays
flat.

### Applications that no longer respond

`niri msg unresponsive-windows` (IPC request `UnresponsiveWindows`) sends an `xdg_wm_base` ping to the application of
each window and lists the windows whose application has not answered after two seconds. Nothing is pinged unless asked.
Filigrane's Force Quit window (`fili-force-quit`) uses it to show which application hangs. The patch was written with
the help of an AI assistant, so it is not proposed upstream either.

## Updates

Filigrane's CI rebuilds `fili-niri` when Void updates niri: the commit is rebased on the new release tag. If it no
longer applies or no longer builds, an issue is opened in the Filigrane repository and the previous `fili-niri` stays
in place. When #2691 is closed, another issue says to try plain niri again.
