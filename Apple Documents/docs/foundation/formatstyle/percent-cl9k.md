---
title: "percent"
path: /documentation/foundation/formatstyle/percent-cl9k
url: https://developer.apple.com/documentation/foundation/formatstyle/percent-cl9k
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# percent

*Type Property*

A style for formatting signed integer types in Swift as a percent representation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var percent: IntegerFormatStyle<Int>.Percent { get }
```

## Discussion

Use the this type property when the call point allows the use of [`IntegerFormatStyle`](../integerformatstyle.md). You typically do this when calling the `formatted` methods of types that conform to [`BinaryInteger`](../../swift/binaryinteger.md).

## See Also

### Applying percentage styles for integers

- [`percent`](percent-9pj79.md) — A style for formatting signed integer types in Swift as a percent representation.
- [`percent`](percent-7r4rl.md) — A style for formatting 8-bit signed integers as a percent representation.
- [`percent`](percent-3qjzh.md) — A style for formatting 16-bit signed integers as a percent representation.
- [`percent`](percent-1f0q.md) — A style for formatting 32-bit signed integers as a percent representation.
- [`percent`](percent-934se.md) — A style for formatting 64-bit signed integers as a percent representation.
- [`percent`](percent-8izzv.md) — A style for formatting 8-bit unsigned integers as a percent representation.
- [`percent`](percent-4kdme.md) — A style for formatting 16-bit unsigned integers as a percent representation.
- [`percent`](percent-2f11j.md) — A style for formatting 32-bit unsigned integers as a percent representation.
- [`percent`](percent-8bxla.md) — A style for formatting 64-bit unsigned integers as a percent representation.
- [`IntegerFormatStyle.Percent`](../integerformatstyle/percent.md) — A format style that converts between integer percentage values and their textual representations.
