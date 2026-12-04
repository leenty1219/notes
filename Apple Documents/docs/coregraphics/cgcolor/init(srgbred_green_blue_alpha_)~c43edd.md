---
title: "init(srgbRed:green:blue:alpha:)"
path: /documentation/coregraphics/cgcolor/init(srgbred:green:blue:alpha:)
url: https://developer.apple.com/documentation/coregraphics/cgcolor/init(srgbred:green:blue:alpha:)
kind: init
module: Core Graphics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(srgbRed:green:blue:alpha:)

*Initializer*

Creates a color in the sRGB color space.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(srgbRed red: CGFloat, green: CGFloat, blue: CGFloat, alpha: CGFloat)
```

## Parameters

- `red`: A red component value `(0.0 - 1.0)`.
- `green`: A green component value `(0.0 - 1.0)`.
- `blue`: A blue component value `(0.0 - 1.0)`.
- `alpha`: An alpha value `(0.0 - 1.0)`.

## Return Value

A color object.

## See Also

### Creating Colors

- [`copy()`](copy().md) — Creates a copy of an existing color.
- [`copy(alpha:)`](copy(alpha_)~cc983e.md) — Creates a copy of an existing color, substituting a new alpha value.
- [`init(genericCMYKCyan:magenta:yellow:black:alpha:)`](init(genericcmykcyan_magenta_yellow_black_alpha_)~c4415b.md) — Creates a color in the Generic CMYK color space.
- [`init(gray:alpha:)`](init(gray_alpha_)~94d60e.md) — Creates a color in the Generic gray color space.
- [`init(genericGrayGamma2_2Gray:alpha:)`](init(genericgraygamma2_2gray_alpha_)~9a72c9.md) — Creates a color in the Generic gray color space with a gamma ramp of 2.2.
- [`init(red:green:blue:alpha:)`](init(red_green_blue_alpha_)~e9cfc9.md) — Creates a color in the Generic RGB color space.
- [`init(colorSpace:components:)`](init(colorspace_components_)~ef05c3.md) — Creates a color using a list of intensity values (including alpha) and an associated color space.
- [`init(patternSpace:pattern:components:)`](init(patternspace_pattern_components_)~2727d7.md) — Creates a color using a list of intensity values (including alpha), a pattern color space, and a pattern.
