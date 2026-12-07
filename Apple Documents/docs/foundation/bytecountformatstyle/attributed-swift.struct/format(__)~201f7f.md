---
title: "format(_:)"
path: /documentation/foundation/bytecountformatstyle/attributed-swift.struct/format(_:)
url: https://developer.apple.com/documentation/foundation/bytecountformatstyle/attributed-swift.struct/format(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# format(_:)

*Instance Method*

Formats a numeric byte count, using this style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func format(_ value: Int64) -> AttributedString
```

## Parameters

- `value`: The 64-bit byte count to format.

## Return Value

A formatted representation of `value`, formatted according to the style’s configuration.

## Discussion

Use this method when you want to create a single style instance, and then use it to format multiple values. To format a single integer, use the [`BinaryInteger`](../../../swift/binaryinteger.md) instance method [`formatted(_:)`](../../../swift/binaryinteger/formatted(__)-4qd73~266924.md), passing in an instance of [`ByteCountFormatStyle.Attributed`](../attributed-swift.struct.md), or [`formatted()`](../../../swift/binaryinteger/formatted().md) to use a default style.
