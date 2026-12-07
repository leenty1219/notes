---
title: "index(_:)"
path: /documentation/coreml/mltensorrangeexpression/index(_:)
url: https://developer.apple.com/documentation/coreml/mltensorrangeexpression/index(_:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# index(_:)

*Type Method*

Slice the tensor at the specified dimension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func index(_ index: Int) -> any MLTensorRangeExpression
```

## Discussion

For example:

```swift
let x = MLTensor(randomNormal: [1, 3, 28, 28], scalarType: Float.self)
let y = x[..., 0] // or x[..., .index(0)]
y.shape // is [1, 3, 28]
```

## See Also

### Slicing the tensor

- [`closedRange(_:stride:)`](closedrange(__stride_)~eef801.md) — Slice the tensor at the specified dimension.
- [`partialRangeFrom(_:stride:)`](partialrangefrom(__stride_)~cb907c.md) — Slice the tensor at the specified dimension.
- [`partialRangeUpTo(_:stride:)`](partialrangeupto(__stride_)~b92cec.md) — Slice the tensor at the specified dimension.
- [`range(_:stride:)`](range(__stride_)~b2038d.md) — Slice the tensor at the specified dimension.
