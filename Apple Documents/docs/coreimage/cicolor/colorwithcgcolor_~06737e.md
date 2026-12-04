---
title: "colorWithCGColor:"
path: /documentation/coreimage/cicolor/colorwithcgcolor:
url: https://developer.apple.com/documentation/coreimage/cicolor/colorwithcgcolor:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# colorWithCGColor:

*Type Method*

Create a Core Image color object with a Core Graphics color object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (instancetype) colorWithCGColor:(CGColorRef) color;
```

## Return Value

 An autoreleased [`CIColor`](../cicolor.md) instance.

## See Also

### Creating Color Objects

- [`init(red:green:blue:)`](init(red_green_blue_)~a78a5a.md) — Create a Core Image color object in the sRGB color space with the specified red, green, and blue component values.
- [`colorWithRed:green:blue:alpha:`](colorwithred_green_blue_alpha_~23483f.md) — Create a Core Image color object in the sRGB color space with the specified red, green, blue, and alpha component values.
- [`init(string:)`](init(string_)~61b880.md) — Create a Core Image color object in the sRGB color space using a string containing the RGBA color component values.
- [`init(red:green:blue:colorSpace:)`](init(red_green_blue_colorspace_)-2og6y~1b25cc.md) — Create a Core Image color object with the specified red, green, and blue component values as measured in the specified color space.
- [`init(red:green:blue:alpha:colorSpace:)`](init(red_green_blue_alpha_colorspace_)-5mvff~27db6c.md) — Create a Core Image color object with the specified red, green, blue, and alpha component values as measured in the specified color space.
