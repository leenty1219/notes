---
title: "CGColorEqualToColor"
path: /documentation/coregraphics/cgcolorequaltocolor
url: https://developer.apple.com/documentation/coregraphics/cgcolorequaltocolor
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorEqualToColor

*Function*

Indicates whether two colors are equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern bool CGColorEqualToColor(CGColorRef color1, CGColorRef color2);
```

## Parameters

- `color1`: The first color to compare.
- `color2`: The second color to compare.

## Return Value

A Boolean value that, if [`true`](../swift/true.md), indicates that the specified colors are equal. If the colors are not equal, the value is [`false`](../swift/false.md).

## Discussion

Two colors are equal if they share the same color space and numerically equal color components.

## See Also

### Examining a Color

- [`alpha`](cgcolor/alpha.md) — Returns the value of the alpha component associated with a color.
- [`colorSpace`](cgcolor/colorspace.md) — Returns the color space associated with a color.
- [`numberOfComponents`](cgcolor/numberofcomponents.md) — Returns the number of color components (including alpha) associated with a color.
- [`pattern`](cgcolor/pattern.md) — Returns the pattern associated with a color in a pattern color space.
- [`CGColorGetComponents`](cgcolorgetcomponents.md) — Returns the values of the color components (including alpha) associated with a color.
