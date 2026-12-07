---
title: "Color.RGBColorSpace"
path: /documentation/swiftui/color/rgbcolorspace
url: https://developer.apple.com/documentation/swiftui/color/rgbcolorspace
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Color.RGBColorSpace

*Enumeration*

A profile that specifies how to interpret a color value for display.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum RGBColorSpace
```

## Topics

### Getting color spaces

- [`Color.RGBColorSpace.sRGB`](rgbcolorspace/srgb.md) — The extended red, green, blue (sRGB) color space.
- [`Color.RGBColorSpace.sRGBLinear`](rgbcolorspace/srgblinear.md) — The extended sRGB color space with a linear transfer function.
- [`Color.RGBColorSpace.displayP3`](rgbcolorspace/displayp3.md) — The Display P3 color space.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a color from component values

- [`init(hue:saturation:brightness:opacity:)`](init(hue_saturation_brightness_opacity_)~b227c6.md) — Creates a constant color from hue, saturation, and brightness values.
- [`init(_:white:opacity:)`](init(__white_opacity_)~78d9e1.md) — Creates a constant grayscale color.
- [`init(_:red:green:blue:opacity:)`](init(__red_green_blue_opacity_)~21eb01.md) — Creates a constant color from red, green, and blue component values.
