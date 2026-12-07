---
title: "partialRangeUpTo(_:stride:)"
path: /documentation/coreml/mltensorrangeexpression/partialrangeupto(_:stride:)
url: https://developer.apple.com/documentation/coreml/mltensorrangeexpression/partialrangeupto(_:stride:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# partialRangeUpTo(_:stride:)

*Type Method*

Slice the tensor at the specified dimension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func partialRangeUpTo(_ range: PartialRangeThrough<Int>, stride: Int = 1) -> any MLTensorRangeExpression
```

## Discussion

For example:

```swift
let x = MLTensor(randomNormal: [1, 3, 28, 28], scalarType: Float.self)
let y = x[..., ...3] // or x[..., .partialRangeThrough(...3, stride: 1)]
y.shape // is [1, 3, 28, 4]
```

## See Also

### Slicing the tensor

- [`closedRange(_:stride:)`](closedrange(__stride_)~eef801.md) — Slice the tensor at the specified dimension.
- [`index(_:)`](index(__)~55ab26.md) — Slice the tensor at the specified dimension.
- [`partialRangeFrom(_:stride:)`](partialrangefrom(__stride_)~cb907c.md) — Slice the tensor at the specified dimension.
- [`range(_:stride:)`](range(__stride_)~b2038d.md) — Slice the tensor at the specified dimension.
