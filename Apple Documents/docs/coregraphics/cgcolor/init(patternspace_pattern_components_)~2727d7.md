---
title: "init(patternSpace:pattern:components:)"
path: /documentation/coregraphics/cgcolor/init(patternspace:pattern:components:)
url: https://developer.apple.com/documentation/coregraphics/cgcolor/init(patternspace:pattern:components:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(patternSpace:pattern:components:)

*Initializer*

Creates a color using a list of intensity values (including alpha), a pattern color space, and a pattern.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(patternSpace space: CGColorSpace, pattern: CGPattern, components: UnsafePointer<CGFloat>)
```

## Parameters

- `space`: A pattern color space for the new color. Core Graphics retains the color space you pass in. On return, you may safely release it.
- `pattern`: A pattern for the new color object. Core Graphics retains the pattern you pass in. On return, you may safely release it.
- `components`: An array of intensity values describing the color. The array should contain `n + 1` values that correspond to the `n` color components in the specified color space, followed by the alpha component. Each component value should be in the range appropriate for the color space. Values outside this range will be clamped to the nearest correct value.

## Return Value

A new color. In Objective-C, you’re responsible for releasing this object using [`CGColorRelease`](../cgcolorrelease.md).

## See Also

### Creating Colors

- [`copy()`](copy().md) — Creates a copy of an existing color.
- [`copy(alpha:)`](copy(alpha_)~cc983e.md) — Creates a copy of an existing color, substituting a new alpha value.
- [`init(genericCMYKCyan:magenta:yellow:black:alpha:)`](init(genericcmykcyan_magenta_yellow_black_alpha_)~c4415b.md) — Creates a color in the Generic CMYK color space.
- [`init(gray:alpha:)`](init(gray_alpha_)~94d60e.md) — Creates a color in the Generic gray color space.
- [`init(genericGrayGamma2_2Gray:alpha:)`](init(genericgraygamma2_2gray_alpha_)~9a72c9.md) — Creates a color in the Generic gray color space with a gamma ramp of 2.2.
- [`init(red:green:blue:alpha:)`](init(red_green_blue_alpha_)~e9cfc9.md) — Creates a color in the Generic RGB color space.
- [`init(srgbRed:green:blue:alpha:)`](init(srgbred_green_blue_alpha_)~c43edd.md) — Creates a color in the sRGB color space.
- [`init(colorSpace:components:)`](init(colorspace_components_)~ef05c3.md) — Creates a color using a list of intensity values (including alpha) and an associated color space.
