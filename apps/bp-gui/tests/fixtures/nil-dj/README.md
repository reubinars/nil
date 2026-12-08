# nil-dj panels

nil-dj 0.3.0's real tab panels, as its `build_tab` sends them with `panel.set`, one per state. Tests and snapshots of plugin pages use these, never invented content.

Regenerate from a nil-dj checkout (its virtualenv has its dependencies):

```sh
~/projects/nil-dj/.venv/bin/python -I generate.py .
```

The tracks are from the UI tests' library (`tests/common`), so they have albums and art.
