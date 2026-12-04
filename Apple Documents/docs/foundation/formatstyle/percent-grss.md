---
title: "percent"
path: /documentation/foundation/formatstyle/percent-grss
url: https://developer.apple.com/documentation/foundation/formatstyle/percent-grss
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# percent

*Type Property*

A style for formatting 16-bit floating-point values as a percent representation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var percent: FloatingPointFormatStyle<Float16>.Percent { get }
```

## Discussion

Use this type property when the call point allows the use of [`FloatingPointFormatStyle`](../floatingpointformatstyle.md). You typically do this when calling the `formatted` methods of types that conform to [`BinaryFloatingPoint`](../../swift/binaryfloatingpoint.md).

## See Also

### Applying percentage styles for floating-point values

- [`percent`](percent-2gva1.md) — A style for formatting the Swift standard single-precision floating-point type as a percent representation.
- [`percent`](percent-6cwuv.md) — A style for formatting the Swift standard single-precision floating-point type as a percent representation.
- [`FloatingPointFormatStyle.Percent`](../floatingpointformatstyle/percent.md) — A format style that converts between floating-point percentage values and their textual representations.
