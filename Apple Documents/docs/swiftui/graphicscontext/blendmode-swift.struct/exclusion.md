---
title: "exclusion"
path: /documentation/swiftui/graphicscontext/blendmode-swift.struct/exclusion
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.struct/exclusion
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# exclusion

*Type Property*

A mode that produces an effect similar to that produced by the difference blend mode, but with lower contrast.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var exclusion: GraphicsContext.BlendMode { get }
```

## Discussion

Source image sample values that are black don’t produce a change; white inverts the background color values.

## See Also

### Inverting

- [`difference`](difference.md) — A mode that subtracts the brighter of the source image sample color or the background image sample color from the other.
