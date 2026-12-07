---
title: "init(concatenating:alongAxis:)"
path: /documentation/coreml/mltensor/init(concatenating:alongaxis:)
url: https://developer.apple.com/documentation/coreml/mltensor/init(concatenating:alongaxis:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(concatenating:alongAxis:)

*Initializer*

Concatenates `tensors` along the `axis` dimension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init(concatenating tensors: some Collection<MLTensor>, alongAxis axis: Int = 0)
```

## Parameters

- `tensors`: The tensors to concatenate. All tensors must have the same rank and all dimensions except `axis` must be equal.
- `axis`: The axis along which to concatenate. Negative values wrap around but must be in the range `[-rank, rank)`, where `rank` is the rank of the provided tensors.

## Discussion

For example:

```swift
// t1 is [[1, 2, 3], [4, 5, 6]]
// t2 is [[7, 8, 9], [10, 11, 12]]
MLTensor(concatenating: [t1, t2]) // is [[1, 2, 3], [4, 5, 6], [7, 8, 9], [10, 11, 12]]
MLTensor(concatenating: [t1, t2], alongAxis: 1) // is [[1, 2, 3, 7, 8, 9], [4, 5, 6, 10, 11, 12]]

// t3 has shape [2, 3]
// t4 has shape [2, 3]
MLTensor(concatenating: [t3, t4]) // has shape [4, 3]
MLTensor(concatenating: [t3, t4], alongAxis: 1) // has shape [2, 6]
```

> **Note**
>
> If you are concatenating along a new axis consider using `MLTensor(stacking:alongAxis:)`.

## See Also

### Creating a tensor

- [`init(_:)`](init(__)~00a2b9.md) — Creates a one-dimensional tensor from scalars.
- [`init(_:alongAxis:)`](init(__alongaxis_)~e82b93.md) — Creates a tensor by stacking the given tensors along the specified axis.
- [`init(_:scalarType:)`](init(__scalartype_)~22da06.md) — Creates a one-dimensional tensor from scalars.
- [`init(bytesNoCopy:shape:scalarType:deallocator:)`](init(bytesnocopy_shape_scalartype_deallocator_)~8fae7c.md) — Creates a tensor with memory content without copying the bytes.
- [`init(linearSpaceFrom:through:count:)`](init(linearspacefrom_through_count_)~73a1f4.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(linearSpaceFrom:through:count:scalarType:)`](init(linearspacefrom_through_count_scalartype_)~e3e094.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(ones:scalarType:)`](init(ones_scalartype_)~f06025.md) — Creates a tensor with all scalars set to ones.
- [`init(randomNormal:mean:standardDeviation:seed:scalarType:)`](init(randomnormal_mean_standarddeviation_seed_scalartype_)~acb509.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a normal distribution.
- [`init(randomUniform:in:seed:scalarType:)`](init(randomuniform_in_seed_scalartype_)~aba0ad.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a uniform distribution in `bounds`.
- [`init(rangeFrom:to:by:)`](init(rangefrom_to_by_)~4c0636.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(rangeFrom:to:by:scalarType:)`](init(rangefrom_to_by_scalartype_)~a0f792.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(repeating:shape:scalarType:)`](init(repeating_shape_scalartype_)~eeef81.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(shape:data:scalarType:)`](init(shape_data_scalartype_)~cedb4b.md) — Creates a tensor by copying the given block of data.
- [`init(shape:scalars:)`](init(shape_scalars_)~01d5ab.md) — Creates a tensor with the specified shape and contiguous scalars in first-major order.
