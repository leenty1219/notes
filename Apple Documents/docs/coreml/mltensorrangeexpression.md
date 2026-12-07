---
title: "MLTensorRangeExpression"
path: /documentation/coreml/mltensorrangeexpression
url: https://developer.apple.com/documentation/coreml/mltensorrangeexpression
kind: protocol
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLTensorRangeExpression

*Protocol*

A type that can be used to slice a dimension of a tensor. Don’t use this type directly.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol MLTensorRangeExpression : Sendable
```

## Topics

### Expanding and squeezing the tensor

- [`newAxis`](mltensorrangeexpression/newaxis.md) — Expand the tensor at the specified dimension.
- [`squeezeAxis`](mltensorrangeexpression/squeezeaxis.md) — Squeeze the tensor at the specified dimension.
- [`fillAll`](mltensorrangeexpression/fillall.md) — The same as the ellipsis literal `...` used to indicate unspecified dimensions of the tensor.

### Slicing the tensor

- [`closedRange(_:stride:)`](mltensorrangeexpression/closedrange(__stride_)~eef801.md) — Slice the tensor at the specified dimension.
- [`index(_:)`](mltensorrangeexpression/index(__)~55ab26.md) — Slice the tensor at the specified dimension.
- [`partialRangeFrom(_:stride:)`](mltensorrangeexpression/partialrangefrom(__stride_)~cb907c.md) — Slice the tensor at the specified dimension.
- [`partialRangeUpTo(_:stride:)`](mltensorrangeexpression/partialrangeupto(__stride_)~b92cec.md) — Slice the tensor at the specified dimension.
- [`range(_:stride:)`](mltensorrangeexpression/range(__stride_)~b2038d.md) — Slice the tensor at the specified dimension.

## Relationships

### Inherits From

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Model tensor

- [`MLTensor`](mltensor.md) — A multi-dimensional array of numerical or Boolean scalars tailored to ML use cases, containing methods to perform transformations and mathematical operations efficiently using a ML compute device.
- [`MLTensorScalar`](mltensorscalar.md) — A type that represents the tensor scalar types supported by the framework. Don’t use this type directly.
- [`pointwiseMin(_:_:)`](pointwisemin(____)~6f5512.md) — Computes the element-wise minimum of two tensors.
- [`pointwiseMax(_:_:)`](pointwisemax(____)~1c15f5.md) — Computes the element-wise minimum between two tensors.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)~6fb06d.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
