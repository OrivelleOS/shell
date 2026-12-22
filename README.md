# OrivelleOS/shell

The first Orivelle shell implementation and visual contract.

The current milestone is a runnable Liquid Glass interaction prototype. It
defines the top bar, workspace controls, launcher, dock, status controls, and
now-playing surface while the compositor APIs settle. The next native client
will replace the browser preview with a Wayland layer-shell surface.

## Design rules

- glass is for navigation and controls, not the content layer;
- every surface uses a controlled tint before transparency;
- blur, edge highlights, and shadows establish depth;
- glass-on-glass stacking is avoided;
- the `Calm glass` control switches to opaque surfaces;
- reduced-motion users receive no decorative motion.

Open `demo/index.html` to view the shell prototype.

