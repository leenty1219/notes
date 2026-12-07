---
title: "shading"
path: /documentation/swiftui/graphicscontext/resolvedtext/shading
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolvedtext/shading
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# shading

*Instance Property*

The shading to fill uncolored text regions with.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var shading: GraphicsContext.Shading
```

## Discussion

This value defaults to the [`foreground`](../shading/foreground.md) shading.

## See Also

### Getting the text properties

- [`firstBaseline(in:)`](firstbaseline(in_)~ebd05b.md) — Gets the distance from the first line’s ascender to its baseline.
- [`lastBaseline(in:)`](lastbaseline(in_)~5b562a.md) — Gets the distance from the first line’s ascender to the last line’s baseline.
- [`measure(in:)`](measure(in_)~c33ebb.md) — Measures the size of the resolved text for a given area into which the text should be placed.
