---
title: "Color.Resolved"
path: /documentation/swiftui/color/resolved
url: https://developer.apple.com/documentation/swiftui/color/resolved
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# Color.Resolved

*Structure*

A concrete color value.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@frozen struct Resolved
```

## Overview

`Color.Resolved` is a set of RGBA values that represent a color that can be shown. The values are stored in the Linear sRGB color space, using extended range. This is a low-level type, most colors are represented by the `Color` type.

> **See Also**
>
> `Color.ResolvedHDR`, `Color`.

## Topics

### Initializers

- [`init(colorSpace:red:green:blue:opacity:)`](resolved/init(colorspace_red_green_blue_opacity_)~db74ad.md) — Creates a resolved color from red, green, and blue component values.

### Instance Properties

- [`blue`](resolved/blue.md) — The amount of blue in the color in the sRGB color space.
- [`cgColor`](resolved/cgcolor.md) — A Core Graphics representation of the color.
- [`green`](resolved/green.md) — The amount of green in the color in the sRGB color space.
- [`linearBlue`](resolved/linearblue.md) — The amount of blue in the color in the sRGB linear color space.
- [`linearGreen`](resolved/lineargreen.md) — The amount of green in the color in the sRGB linear color space.
- [`linearRed`](resolved/linearred.md) — The amount of red in the color in the sRGB linear color space.
- [`opacity`](resolved/opacity.md) — The degree of opacity in the color, given in the range `0` to `1`.
- [`red`](resolved/red.md) — The amount of red in the color in the sRGB color space.

## Relationships

### Conforms To

- [`Animatable`](../animatable.md) — A type that describes how to animate a property of a view.
- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ShapeStyle`](../shapestyle.md) — A color or pattern to use when rendering a shape.
