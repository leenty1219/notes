---
title: "format(_:)"
path: /documentation/foundation/floatingpointformatstyle/format(_:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/format(_:)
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

Use this method when you want to create a single style instance and use it to format multiple floating-point values. The following example creates a style that uses the `en_US` locale, then adds the [`scientific`](../numberformatstyleconfiguration/notation/scientific.md) modifier. It applies this style to all the floating-point values in an array.

```swift
let scientificStyle = FloatingPointFormatStyle<Double>(
    locale: Locale(identifier: "en_US"))
    .notation(.scientific)
let nums = [100.1, 1000.2, 10000.3, 100000.4, 1000000.5]
let formattedNums = nums.map { scientificStyle.format($0) } // ["1.001E2", "1.0002E3", "1.00003E4", "1.000004E5", "1E6"]
```

To format a single floating-point value, use the [`BinaryFloatingPoint`](../../swift/binaryfloatingpoint.md) instance method [`formatted(_:)`](../../swift/binaryfloatingpoint/formatted(__)-4ksqj~03d2e5.md), passing in an instance of [`FloatingPointFormatStyle`](../floatingpointformatstyle.md), or [`formatted()`](../../swift/binaryfloatingpoint/formatted().md) to use a default style.
