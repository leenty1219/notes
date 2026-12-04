---
title: "stringValues"
path: /documentation/coreml/mlsequence/stringvalues
url: https://developer.apple.com/documentation/coreml/mlsequence/stringvalues
kind: property
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# stringValues

*Instance Property*

An array of strings in the sequence.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var stringValues: [String] { get }
```

## Discussion

Only use this property when the sequence’s [`type`](type.md) is [`MLFeatureType.string`](../mlfeaturetype/string.md).

## See Also

### Retrieving the Sequence’s Values

- [`int64Values`](int64values.md) — An array of 64-bit integers in the sequence.
