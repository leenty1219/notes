---
title: "init(_:white:opacity:)"
path: /documentation/swiftui/color/init(_:white:opacity:)
url: https://developer.apple.com/documentation/swiftui/color/init(_:white:opacity:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:white:opacity:)

*Initializer*

Creates a constant grayscale color.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ colorSpace: Color.RGBColorSpace = .sRGB, white: Double, opacity: Double = 1)
```

## Parameters

- `colorSpace`: The profile that specifies how to interpret the color for display. The default is [`Color.RGBColorSpace.sRGB`](rgbcolorspace/srgb.md).
- `white`: A value that indicates how white the color is, with higher values closer to 100% white, and lower values closer to 100% black.
- `opacity`: An optional degree of opacity, given in the range `0` to `1`. A value of `0` means 100% transparency, while a value of `1` means 100% opacity. The default is `1`.

## Discussion

This initializer creates a constant color that doesn’t change based on context. For example, it doesn’t have distinct light and dark appearances, unlike various system-defined colors, or a color that you load from an Asset Catalog with [`init(_:bundle:)`](init(__bundle_)~aaf62a.md).

A standard sRGB color space clamps the `white` component to a range of `0` to `1`, but SwiftUI colors use an extended sRGB color space, so you can use component values outside that range. This makes it possible to create colors using the [`Color.RGBColorSpace.sRGB`](rgbcolorspace/srgb.md) or [`Color.RGBColorSpace.sRGBLinear`](rgbcolorspace/srgblinear.md) color space that make full use of the wider gamut of a display that supports [`Color.RGBColorSpace.displayP3`](rgbcolorspace/displayp3.md).

## See Also

### Creating a color from component values

- [`init(hue:saturation:brightness:opacity:)`](init(hue_saturation_brightness_opacity_)~b227c6.md) — Creates a constant color from hue, saturation, and brightness values.
- [`init(_:red:green:blue:opacity:)`](init(__red_green_blue_opacity_)~21eb01.md) — Creates a constant color from red, green, and blue component values.
- [`Color.RGBColorSpace`](rgbcolorspace.md) — A profile that specifies how to interpret a color value for display.
