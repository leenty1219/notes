---
title: "initWithRed:green:blue:"
path: /documentation/coreimage/cicolor/initwithred:green:blue:
url: https://developer.apple.com/documentation/coreimage/cicolor/initwithred:green:blue:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# initWithRed:green:blue:

*Instance Method*

Initialize a Core Image color object in the sRGB color space with the specified red, green, and blue component values.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```occ
- (instancetype) initWithRed:(CGFloat) red green:(CGFloat) green blue:(CGFloat) blue;
```

## Parameters

- `red`: The color’s unpremultiplied red component value between 0 and 1.
- `green`: The color’s unpremultiplied green component value between 0 and 1.
- `blue`: The color’s unpremultiplied blue component value between 0 and 1.

## Return Value

 An initialized [`CIColor`](../cicolor.md) instance.

## Discussion

On macOS before 10.10, the CIColor’s color space will be Generic RGB.

## See Also

### Initializing Color Objects

- [`init(cgColor:)`](init(cgcolor_)-1hzk4~6be269.md) — Create a Core Image color object with a Core Graphics color object.
- [`init(color:)`](init(color_)~2a42aa.md)
- [`init(red:green:blue:alpha:)`](init(red_green_blue_alpha_)~e9cfc9.md) — Initialize a Core Image color object in the sRGB color space with the specified red, green, blue, and alpha component values.
