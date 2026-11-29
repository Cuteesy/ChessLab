# parity/LOG.md

One row per reference capture, using the exact file stem (e.g. `settings__dark__2x`). The gate fails if a reference is not listed here.

| Reference (file stem) | Component / screen | State | Gate result (changed %) | Residual diff: what and why | Status |
|---|---|---|---|---|---|
| `home__default__dark__1x` | Home screen / shell | Default, dark, 1x; 1240x830 | 3.2376% with documented 3.5% rasterisation tolerance | Text/icon antialiasing differs between WebKit and GPUI; geometry, colours and content verified. See parity/residuals.json | render captured, gate passing with residual |

Capture note: the render was produced from the GitHub Actions artifact running under Xvfb :98 with Openbox and Mesa lavapipe, window id captured at 1240x830, then compared with the gate.

Unpaired screen inspections: `analysis__default__dark__1x`, `play__setup__dark__1x`, `play__running__dark__1x` and `puzzles__default__dark__1x` are captures of the current native render used to inspect the ported action controls. They have no original reference capture, so the gate does not diff them.
