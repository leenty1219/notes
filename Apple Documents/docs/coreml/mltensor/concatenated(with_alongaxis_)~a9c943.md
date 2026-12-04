---
title: "concatenated(with:alongAxis:)"
path: /documentation/coreml/mltensor/concatenated(with:alongaxis:)
url: https://developer.apple.com/documentation/coreml/mltensor/concatenated(with:alongaxis:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# concatenated(with:alongAxis:)

*Instance Method*

Returns a concatenated tensor along the specified axis.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func concatenated(with other: MLTensor, alongAxis axis: Int = 0) -> MLTensor
```

## Parameters

- `other`: The tensor to concatenate. The tensors must have the same dimensions, except for the specified axis.
- `axis`: The axis along which to concatenate. Negative values wrap around but must be in the range `[-rank, rank)`.

## See Also

### Clamping and concatenating

- [`clamped(to:)`](clamped(to_)~7ee3ec.md) — Clamps all elements to the given lower and upper bounds, inclusively.
