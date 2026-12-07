---
title: "destinationIn"
path: /documentation/swiftui/graphicscontext/blendmode-swift.struct/destinationin
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.struct/destinationin
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# destinationIn

*Type Property*

A mode that you use to erase any of the background that isn’t covered by opaque source pixels.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var destinationIn: GraphicsContext.BlendMode { get }
```

## Discussion

This mode implements the equation `R = D*Sa` where

- `R` is the composite image.
- `S` is the source image.
- `Da` is the source background’s alpha value.

## See Also

### Accessing Porter-Duff modes

- [`clear`](clear.md) — A mode that clears any pixels that the source image overwrites.
- [`copy`](copy.md) — A mode that replaces background image samples with source image samples.
- [`sourceIn`](sourcein.md) — A mode that you use to paint the source image, including its transparency, onto the opaque parts of the background.
- [`sourceOut`](sourceout.md) — A mode that you use to paint the source image onto the transparent parts of the background, while erasing the background.
- [`sourceAtop`](sourceatop.md) — A mode that you use to paint the opaque parts of the source image onto the opaque parts of the background.
- [`destinationOver`](destinationover.md) — A mode that you use to paint the source image under the background.
- [`destinationOut`](destinationout.md) — A mode that you use to erase any of the background that is covered by opaque source pixels.
- [`destinationAtop`](destinationatop.md) — A mode that you use to paint the source image under the background, while erasing any of the background not matched by opaque pixels from the source image.
- [`xor`](xor.md) — A mode that you use to clear pixels where both the source and background images are opaque.
