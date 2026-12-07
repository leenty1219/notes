---
title: "Fill Modes"
path: /documentation/quartzcore/fill-modes
url: https://developer.apple.com/documentation/quartzcore/fill-modes
kind: collectionGroup
module: Core Animation
---

# Fill Modes

*API Collection*

These constants determine how the timed object behaves once its active duration has completed. They are used with the [`fillMode`](camediatiming/fillmode.md) property.

## Topics

### Constants

- [`removed`](camediatimingfillmode/removed.md) — The receiver is removed from the presentation when the animation is completed.
- [`forwards`](camediatimingfillmode/forwards.md) — The receiver remains visible in its final state when the animation is completed.
- [`backwards`](camediatimingfillmode/backwards.md) — The receiver clamps values before zero to zero when the animation is completed.
- [`both`](camediatimingfillmode/both.md) — The receiver clamps values at both ends of the object’s time space
