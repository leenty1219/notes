---
title: "format(_:)"
path: /documentation/foundation/integerformatstyle/currency/format(_:)
url: https://developer.apple.com/documentation/foundation/integerformatstyle/currency/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Formats an integer, using this style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Value) -> String
```

## Parameters

- `value`: The integer to format.

## Return Value

A string representation of `value`, formatted according to the style’s configuration.

## Discussion

Use this method when you want to create a single style instance, and then use it to format multiple integers. To format a single integer, use the [`BinaryInteger`](../../../swift/binaryinteger.md) instance method [`formatted(_:)`](../../../swift/binaryinteger/formatted(__)-4qd73~266924.md), passing in an instance of [`IntegerFormatStyle.Currency`](../currency.md), or [`formatted()`](../../../swift/binaryinteger/formatted().md) to use a default style.
