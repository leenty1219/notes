---
title: "init(red:green:blue:alpha:colorSpace:)"
path: /documentation/coreimage/cicolor/init(red:green:blue:alpha:colorspace:)-5mvff
url: https://developer.apple.com/documentation/coreimage/cicolor/init(red:green:blue:alpha:colorspace:)-5mvff
kind: init
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, visionOS 1.0+"
---

# init(red:green:blue:alpha:colorSpace:)

*Initializer*

Create a Core Image color object with the specified red, green, blue, and alpha component values as measured in the specified color space.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, visionOS 1.0+

```swift
convenience init?(red: CGFloat, green: CGFloat, blue: CGFloat, alpha: CGFloat, colorSpace: CGColorSpace)
```

## Parameters

- `red`: The color’s unpremultiplied red component value.
- `green`: The color’s unpremultiplied green component value.
- `blue`: The color’s unpremultiplied blue component value.
- `alpha`: The color’s alpha (opacity) value between 0 and 1.
- `colorSpace`: The color’s `CGColorSpace` which must have `kCGColorSpaceModelRGB`.

## Return Value

 An autoreleased [`CIColor`](../cicolor.md) instance.

## Discussion

This will return `null` if the `CGColorSpace` is not `kCGColorSpaceModelRGB`.

The RGB values can be outside the `0...1` range if the `CGColorSpace` is unclamped.

## See Also

### Creating Color Objects

- [`init(red:green:blue:)`](init(red_green_blue_)~a78a5a.md) — Create a Core Image color object in the sRGB color space with the specified red, green, and blue component values.
- [`init(string:)`](init(string_)~61b880.md) — Create a Core Image color object in the sRGB color space using a string containing the RGBA color component values.
- [`init(red:green:blue:colorSpace:)`](init(red_green_blue_colorspace_)-2og6y~1b25cc.md) — Create a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
