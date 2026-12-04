---
title: "colorBurn"
path: /documentation/swiftui/graphicscontext/blendmode-swift.struct/colorburn
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.struct/colorburn
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# colorBurn

*Type Property*

A mode that darkens background image samples to reflect the source image samples.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var colorBurn: GraphicsContext.BlendMode { get }
```

## Discussion

Source image sample values that specify white do not produce a change.

## See Also

### Darkening

- [`darken`](darken.md) — A mode that creates composite image samples by choosing the darker samples from either the source image or the background.
- [`multiply`](multiply.md) — A mode that multiplies the source image samples with the background image samples.
- [`plusDarker`](plusdarker.md) — A mode that adds the inverse of the color components of the source and background images, and then inverts the result, producing a darkened composite.
