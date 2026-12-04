---
title: "oldestFirst"
path: /documentation/quartzcore/caemitterlayerrendermode/oldestfirst
url: https://developer.apple.com/documentation/quartzcore/caemitterlayerrendermode/oldestfirst
kind: property
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# oldestFirst

*Type Property*

Particles are rendered oldest first. This mode uses source-over compositing.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let oldestFirst: CAEmitterLayerRenderMode
```

## See Also

### Constants

- [`unordered`](unordered.md) — Particles are rendered unordered. This mode uses source-over compositing.
- [`oldestLast`](oldestlast.md) — Particles are rendered oldest last. This mode uses source-over compositing.
- [`backToFront`](backtofront.md) — Particles are rendered from back to front, sorted by z-position. This mode uses source-over compositing.
- [`additive`](additive.md) — The particles are rendered using source-additive compositing.
