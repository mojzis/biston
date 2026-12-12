---
kind: changed
---

A function whose body only stores values on attributes, such as a constructor doing `self.clock = clock` for each of its dependencies, is no longer reported as a clone. A constructor that also computes something is still compared as before.
