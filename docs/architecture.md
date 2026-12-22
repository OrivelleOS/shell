# Shell architecture

```text
orivelle-compositor
        │ Wayland protocol / input / output
        ▼
orivelle-shell (layer-shell client)
   ├── top bar and workspaces
   ├── launcher and search
   ├── dock and running-app state
   ├── notifications and quick settings
   └── accessibility policy
```

The shell is a client of the compositor. It does not become the compositor and
does not own application windows. That boundary lets the visual layer evolve
without destabilizing window management.

