---
title: "padded(forSizes:with:)"
path: /documentation/coreml/mltensor/padded(forsizes:with:)
url: https://developer.apple.com/documentation/coreml/mltensor/padded(forsizes:with:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# padded(forSizes:with:)

*Instance Method*

Returns a tensor padded with the given constant according to the specified padding sizes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func padded(forSizes sizes: [(before: Int, after: Int)], with value: Float) -> MLTensor
```

## Parameters

- `sizes`: An array of tuples describing the size to be inserted before and after each dimension.
- `value`: The constant value used for padding.

## Return Value

The padded tensor.

## Discussion

For example:

```swift
let x = MLTensor(shape: [2, 3], scalars: [
    1, 2, 3,
    4, 5, 6
], scalarType: Float32.self)
let y = x.padded(forSizes: [(0, 0), (2, 2)], with: 0.0)
// [[0, 0, 1, 2, 3, 0, 0],
//  [0, 0, 4, 5, 6, 0, 0]]
```

## See Also

### Padding the tensor

- [`padded(forSizes:mode:)`](padded(forsizes_mode_)~6cb3da.md) — Returns a padded tensor according to the specified padding sizes and mode.
- [`MLTensor.PaddingMode`](paddingmode.md) — A mode that dictates how a tensor is padded.
