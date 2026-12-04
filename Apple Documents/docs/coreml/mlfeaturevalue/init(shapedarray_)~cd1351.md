---
title: "init(shapedArray:)"
path: /documentation/coreml/mlfeaturevalue/init(shapedarray:)
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/init(shapedarray:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(shapedArray:)

*Initializer*

Creates a feature value that contains a shaped array.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
convenience init<Scalar>(shapedArray: MLShapedArray<Scalar>) where Scalar : MLShapedArrayScalar
```

## Parameters

- `shapedArray`: An [`MLShapedArray`](../mlshapedarray.md) instance.

## See Also

### Creating multidimensional feature values

- [`init(multiArray:)`](init(multiarray_)~2a7c43.md) — Creates a feature value that contains a multidimensional array.
