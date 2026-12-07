---
title: "CGColor"
path: /documentation/coregraphics/cgcolor
url: https://developer.apple.com/documentation/coregraphics/cgcolor
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColor

*Class*

A set of components that define a color, with a color space specifying how to interpret them.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGColor
```

## Overview

`CGColor` is the fundamental data type used internally by Core Graphics to represent colors. `CGColor` objects, and the functions that operate on them, provide a fast and convenient way of managing and setting colors directly, especially colors that are reused (such as black for text).

A color object contains a set of components (such as red, green, and blue) that uniquely define a color, and a color space that specifies how those components should be interpreted.

Color objects provide a fast and convenient way to manage and set colors, especially colors that are used repeatedly. Drawing operations use color objects for setting fill and stroke colors, managing alpha, and setting color with a pattern.

[`CGColor`](cgcolor.md) is derived from [`CFTypeRef`](../corefoundation/cftyperef.md) and inherits the properties that all Core Foundation types have in common.

## Topics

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

### Getting System Colors

- [`black`](cgcolor/black.md) — The black color in the Generic gray color space.
- [`white`](cgcolor/white.md) — The white color in the Generic gray color space.
- [`clear`](cgcolor/clear.md) — The clear color in the Generic gray color space.

### Examining a Color

- [`alpha`](cgcolor/alpha.md) — Returns the value of the alpha component associated with a color.
- [`colorSpace`](cgcolor/colorspace.md) — Returns the color space associated with a color.
- [`components`](cgcolor/components.md) — Returns the values of the color components (including alpha) associated with a color.
- [`numberOfComponents`](cgcolor/numberofcomponents.md) — Returns the number of color components (including alpha) associated with a color.
- [`pattern`](cgcolor/pattern.md) — Returns the pattern associated with a color in a pattern color space.

### Converting Between Color Spaces

- [`conversionTRCSize`](cgcolor/conversiontrcsize.md)
- [`converted(to:intent:options:)`](cgcolor/converted(to_intent_options_)~0a28b1.md) — Creates a new color in a different color space that matches the provided color.

### Working with Core Foundation Types

- [`typeID`](cgcolor/typeid.md) — Returns the Core Foundation type identifier for a color data type.

### Type Properties

- [`conversionBlackPointCompensation`](cgcolor/conversionblackpointcompensation.md) — An option for whether to apply black point compensation when converting between color profiles.

### Initializers

- [`init(headroom:colorSpace:red:green:blue:alpha:)`](cgcolor/init(headroom_colorspace_red_green_blue_alpha_)~8bcfea.md)

### Instance Properties

- [`contentHeadroom`](cgcolor/contentheadroom.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### Colors and Fonts

- [`CGColorConversionInfo`](cgcolorconversioninfo.md) — An object that describes how to convert between color spaces for use by other system services.
- [`CGColorSpace`](cgcolorspace.md) — A profile that specifies how to interpret a color value for display.
- [`CGFont`](cgfont.md) — A set of character glyphs and layout information for drawing text.
