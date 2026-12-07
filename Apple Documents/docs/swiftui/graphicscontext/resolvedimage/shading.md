---
title: "shading"
path: /documentation/swiftui/graphicscontext/resolvedimage/shading
url: https://developer.apple.com/documentation/swiftui/graphicscontext/resolvedimage/shading
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# shading

*Instance Property*

An optional shading to fill the image with.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var shading: GraphicsContext.Shading?
```

## Discussion

The value of this property defaults to [`foreground`](../shading/foreground.md) for template images, and to `nil` otherwise.

## See Also

### Getting the image properties

- [`size`](size.md) — The size of the image.
- [`baseline`](baseline.md) — The distance from the top of the image to its baseline.
