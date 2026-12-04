---
title: "color(_:white:opacity:)"
path: /documentation/swiftui/graphicscontext/shading/color(_:white:opacity:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/shading/color(_:white:opacity:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# color(_:white:opacity:)

*Type Method*

Returns a shading instance that fills with a monochrome color in the given color space.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func color(_ colorSpace: Color.RGBColorSpace = .sRGB, white: Double, opacity: Double = 1) -> GraphicsContext.Shading
```

## Parameters

- `colorSpace`: The RGB color space used to define the color. The default is [`Color.RGBColorSpace.sRGB`](../../color/rgbcolorspace/srgb.md).
- `white`: The value to use for each of the red, green, and blue components of the color.
- `opacity`: The opacity of the color. The default is `1`, which means fully opaque.

## Return Value

A shading instance filled with a color.

## See Also

### Colors

- [`color(_:)`](color(__)~ab0d99.md) — Returns a shading instance that fills with a color.
- [`color(_:red:green:blue:opacity:)`](color(__red_green_blue_opacity_)~c38d09.md) — Returns a shading instance that fills with a color in the given color space.
