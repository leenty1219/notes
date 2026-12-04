---
title: "colorWithRed:green:blue:alpha:"
path: /documentation/coreimage/cicolor/colorwithred:green:blue:alpha:
url: https://developer.apple.com/documentation/coreimage/cicolor/colorwithred:green:blue:alpha:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# colorWithRed:green:blue:alpha:

*Type Method*

Create a Core Image color object in the sRGB color space with the specified red, green, blue, and alpha component values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (instancetype) colorWithRed:(CGFloat) red green:(CGFloat) green blue:(CGFloat) blue alpha:(CGFloat) alpha;
```

## Parameters

- `red`: The color’s unpremultiplied red component value between 0 and 1.
- `green`: The color’s unpremultiplied green component value between 0 and 1.
- `blue`: The color’s unpremultiplied blue component value between 0 and 1.
- `alpha`: The color’s alpha (opacity) value between 0 and 1.

## Return Value

 An autoreleased [`CIColor`](../cicolor.md) instance.

## Discussion

On macOS before 10.10, the CIColor’s color space will be Generic RGB.

## See Also

### Creating Color Objects

- [`colorWithCGColor:`](colorwithcgcolor_~06737e.md) — Create a Core Image color object with a Core Graphics color object.
- [`init(red:green:blue:)`](init(red_green_blue_)~a78a5a.md) — Create a Core Image color object in the sRGB color space with the specified red, green, and blue component values.
- [`init(string:)`](init(string_)~61b880.md) — Create a Core Image color object in the sRGB color space using a string containing the RGBA color component values.
- [`init(red:green:blue:colorSpace:)`](init(red_green_blue_colorspace_)-2og6y~1b25cc.md) — Create a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
- [`init(red:green:blue:alpha:colorSpace:)`](init(red_green_blue_alpha_colorspace_)-5mvff~27db6c.md) — Create a Core Image color object with the specified red, green, blue, and alpha component values as measured in the specified color space.
