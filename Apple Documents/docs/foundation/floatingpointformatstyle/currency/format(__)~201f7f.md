---
title: "format(_:)"
path: /documentation/foundation/floatingpointformatstyle/currency/format(_:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/currency/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Formats a floating-point value, using this style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Value) -> String
```

## Parameters

- `value`: The floating-point value to format.

## Return Value

A string representation of `value`, formatted according to the style’s configuration.

## Discussion

Use this method when you want to create a single style instance, and then use it to format multiple floating-point values. To format a single value, use the [`BinaryFloatingPoint`](../../../swift/binaryfloatingpoint.md) instance method [`formatted(_:)`](../../../swift/binaryfloatingpoint/formatted(__)-83x4n~c6ed1b.md), passing in an instance of [`FloatingPointFormatStyle.Currency`](../currency.md).
