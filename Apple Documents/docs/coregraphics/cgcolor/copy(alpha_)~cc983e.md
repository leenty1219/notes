---
title: "copy(alpha:)"
path: /documentation/coregraphics/cgcolor/copy(alpha:)
url: https://developer.apple.com/documentation/coregraphics/cgcolor/copy(alpha:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# copy(alpha:)

*Instance Method*

Creates a copy of an existing color, substituting a new alpha value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func copy(alpha: CGFloat) -> CGColor?
```

## Parameters

- `alpha`: A value that specifies the desired opacity of the copy. Values outside the range `[0,1]` are clamped to `0` or `1`.

## Return Value

A copy of the specified color, using the specified alpha value. In Objective-C, you’re responsible for releasing this object using [`CGColorRelease`](../cgcolorrelease.md).

## See Also

### Creating Colors

- [`copy()`](copy().md) — Creates a copy of an existing color.
- [`init(genericCMYKCyan:magenta:yellow:black:alpha:)`](init(genericcmykcyan_magenta_yellow_black_alpha_)~c4415b.md) — Creates a color in the Generic CMYK color space.
- [`init(gray:alpha:)`](init(gray_alpha_)~94d60e.md) — Creates a color in the Generic gray color space.
- [`init(genericGrayGamma2_2Gray:alpha:)`](init(genericgraygamma2_2gray_alpha_)~9a72c9.md) — Creates a color in the Generic gray color space with a gamma ramp of 2.2.
- [`init(red:green:blue:alpha:)`](init(red_green_blue_alpha_)~e9cfc9.md) — Creates a color in the Generic RGB color space.
- [`init(srgbRed:green:blue:alpha:)`](init(srgbred_green_blue_alpha_)~c43edd.md) — Creates a color in the sRGB color space.
- [`init(colorSpace:components:)`](init(colorspace_components_)~ef05c3.md) — Creates a color using a list of intensity values (including alpha) and an associated color space.
- [`init(patternSpace:pattern:components:)`](init(patternspace_pattern_components_)~2727d7.md) — Creates a color using a list of intensity values (including alpha), a pattern color space, and a pattern.
