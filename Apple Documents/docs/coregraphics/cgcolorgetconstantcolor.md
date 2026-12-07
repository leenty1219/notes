---
title: "CGColorGetConstantColor"
path: /documentation/coregraphics/cgcolorgetconstantcolor
url: https://developer.apple.com/documentation/coregraphics/cgcolorgetconstantcolor
kind: func
module: Core Graphics
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.5+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# CGColorGetConstantColor

*Function*

Returns a color object that represents a constant color.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 10.5+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```occ
extern CGColorRefCGColorGetConstantColor(CFStringRef colorName);
```

## Parameters

- `colorName`: A color name. You can pass any of constants in [Getting System Colors](cgcolor.md#Getting-System-Colors).

## Return Value

A color object.

## Discussion

As this function is not a “Copy” or “Create” function, it does not necessarily return a new reference each time it’s called. As a consequence, you should not release the returned value. However, colors returned from this function can be retained and released in a properly nested fashion, just as any other Core Foundation type can.

## See Also

### Creating Colors

- [`copy()`](cgcolor/copy().md) — Creates a copy of an existing color.
- [`copy(alpha:)`](cgcolor/copy(alpha_)~cc983e.md) — Creates a copy of an existing color, substituting a new alpha value.
- [`init(genericCMYKCyan:magenta:yellow:black:alpha:)`](cgcolor/init(genericcmykcyan_magenta_yellow_black_alpha_)~c4415b.md) — Creates a color in the Generic CMYK color space.
- [`init(gray:alpha:)`](cgcolor/init(gray_alpha_)~94d60e.md) — Creates a color in the Generic gray color space.
- [`init(genericGrayGamma2_2Gray:alpha:)`](cgcolor/init(genericgraygamma2_2gray_alpha_)~9a72c9.md) — Creates a color in the Generic gray color space with a gamma ramp of 2.2.
- [`init(red:green:blue:alpha:)`](cgcolor/init(red_green_blue_alpha_)~e9cfc9.md) — Creates a color in the Generic RGB color space.
- [`init(srgbRed:green:blue:alpha:)`](cgcolor/init(srgbred_green_blue_alpha_)~c43edd.md) — Creates a color in the sRGB color space.
- [`init(colorSpace:components:)`](cgcolor/init(colorspace_components_)~ef05c3.md) — Creates a color using a list of intensity values (including alpha) and an associated color space.
- [`init(patternSpace:pattern:components:)`](cgcolor/init(patternspace_pattern_components_)~2727d7.md) — Creates a color using a list of intensity values (including alpha), a pattern color space, and a pattern.
