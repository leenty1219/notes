---
title: "opaque"
path: /documentation/swiftui/graphicscontext/bluroptions/opaque
url: https://developer.apple.com/documentation/swiftui/graphicscontext/bluroptions/opaque
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# opaque

*Type Property*

An option that causes the filter to ensure the result is completely opaque.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var opaque: GraphicsContext.BlurOptions { get }
```

## Discussion

The filter ensure opacity by dividing each pixel by its alpha value. The result may be undefined if the input to the filter isn’t also completely opaque.

## See Also

### Getting blur options

- [`dithersResult`](dithersresult.md) — An option that causes the filter to dither the result, to reduce banding.
