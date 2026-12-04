---
title: "luminosity"
path: /documentation/swiftui/graphicscontext/blendmode-swift.struct/luminosity
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.struct/luminosity
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# luminosity

*Type Property*

A mode that uses the hue and saturation of the background with the luminance of the source image.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var luminosity: GraphicsContext.BlendMode { get }
```

## Discussion

This mode creates an effect that is inverse to the effect created by the [`color`](color.md) mode.

## See Also

### Mixing color components

- [`hue`](hue.md) — A mode that uses the luminance and saturation values of the background with the hue of the source image.
- [`saturation`](saturation.md) — A mode that uses the luminance and hue values of the background with the saturation of the source image.
- [`color`](color.md) — A mode that uses the luminance values of the background with the hue and saturation values of the source image.
