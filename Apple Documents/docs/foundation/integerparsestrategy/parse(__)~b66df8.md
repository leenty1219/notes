---
title: "parse(_:)"
path: /documentation/foundation/integerparsestrategy/parse(_:)
url: https://developer.apple.com/documentation/foundation/integerparsestrategy/parse(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# parse(_:)

*Instance Method*

Parses an integer string in accordance with this strategy and returns the parsed value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func parse(_ value: String) throws -> Format.FormatInput
```

## Parameters

- `value`: The string to parse.

## Return Value

The parsed integer value.

## Discussion

Use this method to repeatedly parse integer strings with the same [`IntegerParseStrategy`](../integerparsestrategy.md). To parse a single integer string, use the initializers inherited from [`BinaryInteger`](../../swift/binaryinteger.md) that take a [`String`](../../swift/string.md) and a [`FormatStyle`](../formatstyle.md) as parameters.

This method throws an error if the parse strategy can’t parse the provided string.
