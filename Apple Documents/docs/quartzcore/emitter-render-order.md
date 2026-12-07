---
title: "Emitter Render Order"
path: /documentation/quartzcore/emitter-render-order
url: https://developer.apple.com/documentation/quartzcore/emitter-render-order
kind: collectionGroup
module: Core Animation
---

# Emitter Render Order

*API Collection*

These constants specify the order that emitter cells are composited. They are used by the [`renderMode`](caemitterlayer/rendermode.md) property.

## Topics

### Constants

- [`unordered`](caemitterlayerrendermode/unordered.md) — Particles are rendered unordered. This mode uses source-over compositing.
- [`oldestFirst`](caemitterlayerrendermode/oldestfirst.md) — Particles are rendered oldest first. This mode uses source-over compositing.
- [`oldestLast`](caemitterlayerrendermode/oldestlast.md) — Particles are rendered oldest last. This mode uses source-over compositing.
- [`backToFront`](caemitterlayerrendermode/backtofront.md) — Particles are rendered from back to front, sorted by z-position. This mode uses source-over compositing.
- [`additive`](caemitterlayerrendermode/additive.md) — The particles are rendered using source-additive compositing.

## See Also

### Constants

- [Emitter Shape](emitter-shape.md) — The emission shape is a one, two or three dimensional shape that defines where the emitted particles originate. The shapes are defined by a subset of [`emitterPosition`](caemitterlayer/emitterposition.md), [`emitterZPosition`](caemitterl...
- [Emitter Modes](emitter-modes.md) — These constants specify the possible emitter modes. They are used by the [`emitterMode`](caemitterlayer/emittermode.md) property.
