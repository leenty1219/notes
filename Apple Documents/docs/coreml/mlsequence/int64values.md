---
title: "int64Values"
path: /documentation/coreml/mlsequence/int64values
url: https://developer.apple.com/documentation/coreml/mlsequence/int64values
kind: property
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# int64Values

*Instance Property*

An array of 64-bit integers in the sequence.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var int64Values: [NSNumber] { get }
```

## Discussion

Only use this property when the sequence’s [`type`](type.md) is [`MLFeatureType.int64`](../mlfeaturetype/int64.md).

## See Also

### Retrieving the Sequence’s Values

- [`stringValues`](stringvalues.md) — An array of strings in the sequence.
