---
title: "saturation"
path: /documentation/swiftui/graphicscontext/blendmode-swift.struct/saturation
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.struct/saturation
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# saturation

*Type Property*

A mode that uses the luminance and hue values of the background with the saturation of the source image.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var saturation: GraphicsContext.BlendMode { get }
```

## Discussion

Areas of the background that have no saturation — namely, pure gray areas — don’t produce a change.

## See Also

### Mixing color components

- [`hue`](hue.md) — A mode that uses the luminance and saturation values of the background with the hue of the source image.
- [`color`](color.md) — A mode that uses the luminance values of the background with the hue and saturation values of the source image.
- [`luminosity`](luminosity.md) — A mode that uses the hue and saturation of the background with the luminance of the source image.
