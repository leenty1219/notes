---
title: "format(_:)"
path: /documentation/foundation/decimal/formatstyle/percent/format(_:)
url: https://developer.apple.com/documentation/foundation/decimal/formatstyle/percent/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Formats an decimal, using this style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Decimal) -> String
```

## Parameters

- `value`: The decimal to format.

## Return Value

A string representation of `value`, formatted according to the style’s configuration.

## Discussion

Use this method when you want to create a single style instance, and then use it to format multiple decimal. To format a single integer, use the 1414588 instance method [`formatted(_:)`](../../formatted(__)~a4aaa2.md), passing in an instance of [`Decimal.FormatStyle.Percent`](../percent.md), or call [`formatted()`](../../formatted().md) to use a default style.
