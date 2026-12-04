---
title: "init(randomNormal:mean:standardDeviation:seed:scalarType:)"
path: /documentation/coreml/mltensor/init(randomnormal:mean:standarddeviation:seed:scalartype:)
url: https://developer.apple.com/documentation/coreml/mltensor/init(randomnormal:mean:standarddeviation:seed:scalartype:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(randomNormal:mean:standardDeviation:seed:scalarType:)

*Initializer*

Creates a tensor with the specified shape, randomly sampling scalar values from a normal distribution.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init<Scalar>(randomNormal shape: [Int], mean: Scalar = Scalar.init(0.0), standardDeviation: Scalar = Scalar.init(1.0), seed: UInt64? = nil, scalarType: Scalar.Type = Scalar.self) where Scalar : MLTensorScalar, Scalar : BinaryFloatingPoint
```

## Parameters

- `shape`: The shape of the tensor.
- `mean`: The mean of the distribution.
- `standardDeviation`: The standard deviation of the distribution.
- `seed`: The random seed.
- `scalarType`: The scalar type.

## Discussion

> **Note**
>
> Using the same seed produces the same result only when dispatched to the same compute device.

## See Also

### Creating a tensor

- [`init(_:)`](init(__)~00a2b9.md) — Creates a one-dimensional tensor from scalars.
- [`init(_:alongAxis:)`](init(__alongaxis_)~e82b93.md) — Creates a tensor by stacking the given tensors along the specified axis.
- [`init(_:scalarType:)`](init(__scalartype_)~22da06.md) — Creates a one-dimensional tensor from scalars.
- [`init(bytesNoCopy:shape:scalarType:deallocator:)`](init(bytesnocopy_shape_scalartype_deallocator_)~8fae7c.md) — Creates a tensor with memory content without copying the bytes.
- [`init(concatenating:alongAxis:)`](init(concatenating_alongaxis_)~58c009.md) — Concatenates `tensors` along the `axis` dimension.
- [`init(linearSpaceFrom:through:count:)`](init(linearspacefrom_through_count_)~73a1f4.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(linearSpaceFrom:through:count:scalarType:)`](init(linearspacefrom_through_count_scalartype_)~e3e094.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(ones:scalarType:)`](init(ones_scalartype_)~f06025.md) — Creates a tensor with all scalars set to ones.
- [`init(randomUniform:in:seed:scalarType:)`](init(randomuniform_in_seed_scalartype_)~aba0ad.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a uniform distribution in `bounds`.
- [`init(rangeFrom:to:by:)`](init(rangefrom_to_by_)~4c0636.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(rangeFrom:to:by:scalarType:)`](init(rangefrom_to_by_scalartype_)~a0f792.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(repeating:shape:scalarType:)`](init(repeating_shape_scalartype_)~eeef81.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(shape:data:scalarType:)`](init(shape_data_scalartype_)~cedb4b.md) — Creates a tensor by copying the given block of data.
- [`init(shape:scalars:)`](init(shape_scalars_)~01d5ab.md) — Creates a tensor with the specified shape and contiguous scalars in first-major order.
