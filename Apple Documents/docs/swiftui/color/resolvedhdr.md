---
title: "Color.ResolvedHDR"
path: /documentation/swiftui/color/resolvedhdr
url: https://developer.apple.com/documentation/swiftui/color/resolvedhdr
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Color.ResolvedHDR

*Structure*

A concrete color value, including HDR headroom information.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen struct ResolvedHDR
```

## Overview

`Color.ResolvedHDR` is a set of RGBA values that represent a color that can be shown. The color components are stored in the extended sRGB color space and may contain a “headroom” value describing how the color is rendered for displays with different dynamic ranges. This is a low-level type, most colors are represented by the `Color` type.

> **See Also**
>
> `Color.Resolved`, `Color`.

## Topics

### Creating a concrete color value

- [`init(_:headroom:)`](resolvedhdr/init(__headroom_)~bdeb7c.md) — Initializes a new resolved color value.

### Getting color properties

- [`red`](resolvedhdr/red.md) — The amount of red in the color in the extended sRGB color space.
- [`green`](resolvedhdr/green.md) — The amount of green in the color in the extended sRGB color space.
- [`blue`](resolvedhdr/blue.md) — The amount of blue in the color in the extended sRGB color space.
- [`linearRed`](resolvedhdr/linearred.md) — The amount of red in the color in the extended sRGB color space variant with linear gamma.
- [`linearGreen`](resolvedhdr/lineargreen.md) — The amount of green in the color in the extended sRGB color space variant with linear gamma.
- [`linearBlue`](resolvedhdr/linearblue.md) — The amount of blue in the color in the extended sRGB color space variant with linear gamma.
- [`opacity`](resolvedhdr/opacity.md) — The opacity of the color, in the range `0` to `1`.
- [`headroom`](resolvedhdr/headroom.md) — The content headroom of the color.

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

## See Also

### Working with high dynamic range (HDR) colors

- [`resolveHDR(in:)`](resolvehdr(in_)~90fdbf.md) — Evaluates this color to a resolved color with content headroom, given a set of environment values.
