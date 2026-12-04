---
title: "AnnotationOverflowResolution.Strategy"
path: /documentation/charts/annotationoverflowresolution/strategy
url: https://developer.apple.com/documentation/charts/annotationoverflowresolution/strategy
kind: struct
module: Swift Charts
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AnnotationOverflowResolution.Strategy

*Structure*

Strategies for annotation overflow resolution.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct Strategy
```

## Topics

### Type Properties

- [`automatic`](strategy/automatic.md) — Automatically chooses a overflow resolution.
- [`disabled`](strategy/disabled.md) — Places the annotation “as-is”.
- [`fit`](strategy/fit.md) — Fits the annotation automatically, adjusting its position to ensure it doesn’t overflow.
- [`padScale`](strategy/padscale.md) — Pads the scale of the chart to make space for the annotation.

### Type Methods

- [`fit(to:)`](strategy/fit(to_)~ecb1f5.md) — Fits the annotation to the given boundary, adjusting its position to ensure it doesn’t overflow.
