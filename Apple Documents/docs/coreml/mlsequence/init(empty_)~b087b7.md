---
title: "init(empty:)"
path: /documentation/coreml/mlsequence/init(empty:)
url: https://developer.apple.com/documentation/coreml/mlsequence/init(empty:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(empty:)

*Initializer*

Creates an empty sequence of strings or integers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
convenience init(empty type: MLFeatureType)
```

## Parameters

- `type`: An [`MLFeatureType`](../mlfeaturetype.md) instance that determines the sequence’s element type, which must be either [`MLFeatureType.string`](../mlfeaturetype/string.md) or [`MLFeatureType.int64`](../mlfeaturetype/int64.md).

## See Also

### Creating a sequence

- [`init(strings:)`](init(strings_)~dcbd56.md) — Creates a sequence of strings from a string array.
- [`init(int64s:)`](init(int64s_)~1e26b7.md) — Creates a sequence of integers from an array of numbers.
