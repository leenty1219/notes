---
title: "number"
path: /documentation/foundation/formatstyle/number-3luf2
url: https://developer.apple.com/documentation/foundation/formatstyle/number-3luf2
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# number

*Type Property*

A style for formatting decimal values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var number: Decimal.FormatStyle { get }
```

## Discussion

Use this type property when the call point allows the use of [`Decimal.FormatStyle`](../decimal/formatstyle.md). You typically do this when calling the [`formatted(_:)`](../decimal/formatted(__)~a4aaa2.md) method of [`Decimal`](../decimal.md).

## See Also

### Applying numeric styles for decimals

- [`Decimal.FormatStyle`](../decimal/formatstyle.md) — A structure that converts between decimal values and their textual representations.
