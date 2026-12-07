---
title: "init(stacking:alongAxis:)"
path: /documentation/coreml/mltensor/init(stacking:alongaxis:)
url: https://developer.apple.com/documentation/coreml/mltensor/init(stacking:alongaxis:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(stacking:alongAxis:)

*Initializer*

Stacks the given tensors along the `axis` dimension into a new tensor with rank one higher than the current tensor and each tensor.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init(stacking tensors: some Collection<MLTensor>, alongAxis axis: Int = 0)
```

## Parameters

- `tensors`: The tensors to stack. All tensors must have the same shape and scalar type.
- `axis`: The axis along which to stack. Negative values wrap around but must be in the range `[-rank, rank]`, where `rank` is the rank of the provided tensors.

## Discussion

Given that `tensors` all have shape `[A, B, C]`, and `tensors.count = N`, then:

- if `axis == 0` then the resulting tensor will have the shape `[N, A, B, C]`.
- if `axis == 1` then the resulting tensor will have the shape `[A, N, B, C]`.
- etc.

For example:

```swift
// 'x' is [1, 4]
// 'y' is [2, 5]
// 'z' is [3, 6]
MLTensor(stacking: [x, y, z]) // is [[1, 4], [2, 5], [3, 6]]
MLTensor(stacking: [x, y, z], alongAxis: 1) // is [[1, 2, 3], [4, 5, 6]]
```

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
- [`init(randomNormal:mean:standardDeviation:seed:scalarType:)`](init(randomnormal_mean_standarddeviation_seed_scalartype_)~acb509.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a normal distribution.
- [`init(randomUniform:in:seed:scalarType:)`](init(randomuniform_in_seed_scalartype_)~aba0ad.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a uniform distribution in `bounds`.
- [`init(rangeFrom:to:by:)`](init(rangefrom_to_by_)~4c0636.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(rangeFrom:to:by:scalarType:)`](init(rangefrom_to_by_scalartype_)~a0f792.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(repeating:shape:scalarType:)`](init(repeating_shape_scalartype_)~eeef81.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(shape:data:scalarType:)`](init(shape_data_scalartype_)~cedb4b.md) — Creates a tensor by copying the given block of data.
