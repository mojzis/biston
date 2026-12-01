---
kind: added
---

`[suppress] functions` in `biston.toml` takes function name patterns, such as `["__init__"]` or `["test_*"]`, and leaves every function with a matching name out of the scan. They are counted as "function(s) by config name" on the `Suppressed:` line.
