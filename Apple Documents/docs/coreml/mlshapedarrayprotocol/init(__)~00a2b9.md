---
title: "init(_:)"
path: /documentation/coreml/mlshapedarrayprotocol/init(_:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/init(_:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a shaped array type from a multiarray.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ multiArray: MLMultiArray)
```

## Parameters

- `multiArray`: An [`MLMultiArray`](../mlmultiarray.md) with the same underlying type as the shaped array type.

## See Also

### Creating a shaped array type from another type

- [`init(converting:)`](init(converting_)~76f787.md) — Initialize by converting a MLMultiArray of different scalar type.
