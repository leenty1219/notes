---
title: "init(red:green:blue:)"
path: /documentation/coreimage/cicolor/init(red:green:blue:)
url: https://developer.apple.com/documentation/coreimage/cicolor/init(red:green:blue:)
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# init(red:green:blue:)

*Initializer*

Create a Core Image color object in the sRGB color space with the specified red, green, and blue component values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
convenience init(red: CGFloat, green: CGFloat, blue: CGFloat)
```

## Parameters

- `red`: The color’s unpremultiplied red component value between 0 and 1.
- `green`: The color’s unpremultiplied green component value between 0 and 1.
- `blue`: The color’s unpremultiplied blue component value between 0 and 1.

## Return Value

 An autoreleased [`CIColor`](../cicolor.md) instance.

## Discussion

On macOS before 10.10, the CIColor’s color space will be Generic RGB.

## See Also

### Creating Color Objects

- [`init(string:)`](init(string_)~61b880.md) — Create a Core Image color object in the sRGB color space using a string containing the RGBA color component values.
- [`init(red:green:blue:colorSpace:)`](init(red_green_blue_colorspace_)-2og6y~1b25cc.md) — Create a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
- [`init(red:green:blue:alpha:colorSpace:)`](init(red_green_blue_alpha_colorspace_)-5mvff~27db6c.md) — Create a Core Image color object with the specified red, green, blue, and alpha component values as measured in the specified color space.
