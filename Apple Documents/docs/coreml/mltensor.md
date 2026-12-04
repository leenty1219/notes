---
title: "MLTensor"
path: /documentation/coreml/mltensor
url: https://developer.apple.com/documentation/coreml/mltensor
kind: struct
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLTensor

*Structure*

A multi-dimensional array of numerical or Boolean scalars tailored to ML use cases, containing methods to perform transformations and mathematical operations efficiently using a ML compute device.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct MLTensor
```

## Topics

### Creating a tensor

- [`init(_:)`](mltensor/init(__)~00a2b9.md) — Creates a one-dimensional tensor from scalars.
- [`init(_:alongAxis:)`](mltensor/init(__alongaxis_)~e82b93.md) — Creates a tensor by stacking the given tensors along the specified axis.
- [`init(_:scalarType:)`](mltensor/init(__scalartype_)~22da06.md) — Creates a one-dimensional tensor from scalars.
- [`init(bytesNoCopy:shape:scalarType:deallocator:)`](mltensor/init(bytesnocopy_shape_scalartype_deallocator_)~8fae7c.md) — Creates a tensor with memory content without copying the bytes.
- [`init(concatenating:alongAxis:)`](mltensor/init(concatenating_alongaxis_)~58c009.md) — Concatenates `tensors` along the `axis` dimension.
- [`init(linearSpaceFrom:through:count:)`](mltensor/init(linearspacefrom_through_count_)~73a1f4.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(linearSpaceFrom:through:count:scalarType:)`](mltensor/init(linearspacefrom_through_count_scalartype_)~e3e094.md) — Creates a one-dimensional tensor representing a sequence from a starting value, up to and including an end value, spaced evenly to generate the number of values specified.
- [`init(ones:scalarType:)`](mltensor/init(ones_scalartype_)~f06025.md) — Creates a tensor with all scalars set to ones.
- [`init(randomNormal:mean:standardDeviation:seed:scalarType:)`](mltensor/init(randomnormal_mean_standarddeviation_seed_scalartype_)~acb509.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a normal distribution.
- [`init(randomUniform:in:seed:scalarType:)`](mltensor/init(randomuniform_in_seed_scalartype_)~aba0ad.md) — Creates a tensor with the specified shape, randomly sampling scalar values from a uniform distribution in `bounds`.
- [`init(rangeFrom:to:by:)`](mltensor/init(rangefrom_to_by_)~4c0636.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(rangeFrom:to:by:scalarType:)`](mltensor/init(rangefrom_to_by_scalartype_)~a0f792.md) — Creates a one-dimensional tensor representing a sequence from a starting value to, but not including, an end value, stepping by the specified amount.
- [`init(repeating:shape:)`](mltensor/init(repeating_shape_)~775372.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(repeating:shape:scalarType:)`](mltensor/init(repeating_shape_scalartype_)~eeef81.md) — Creates a tensor with the specified shape and a single, repeated scalar value.
- [`init(shape:data:scalarType:)`](mltensor/init(shape_data_scalartype_)~cedb4b.md) — Creates a tensor by copying the given block of data.
- [`init(shape:scalars:)`](mltensor/init(shape_scalars_)~01d5ab.md) — Creates a tensor with the specified shape and contiguous scalars in first-major order.
- [`init(shape:scalars:scalarType:)`](mltensor/init(shape_scalars_scalartype_)~9cc8dc.md) — Creates a tensor with the specified shape and contiguous scalars in row-major order.
- [`init(stacking:alongAxis:)`](mltensor/init(stacking_alongaxis_)~bf1d8b.md) — Stacks the given tensors along the `axis` dimension into a new tensor with rank one higher than the current tensor and each tensor.
- [`init(unsafeUninitializedShape:scalarType:initializingWith:)`](mltensor/init(unsafeuninitializedshape_scalartype_initializingwith_)~e2712a.md) — Creates a tensor with the specified shape, then calls the given closure with a buffer covering the tensor’s uninitialized memory.
- [`init(zeros:scalarType:)`](mltensor/init(zeros_scalartype_)~61997d.md) — Creates a tensor with all scalars set to zero.

### Accessing tensor properties

- [`isScalar`](mltensor/isscalar.md) — A Boolean value indicating whether the tensor is a scalar (when the `rank` is equal to `0`) or not.
- [`rank`](mltensor/rank.md) — The number of dimensions of the tensor.
- [`scalarCount`](mltensor/scalarcount.md) — The number of scalar elements in the tensor.
- [`scalarType`](mltensor/scalartype.md) — The type of scalars in the tensor.
- [`shape`](mltensor/shape.md) — The shape of the tensor.

### Getting the sum

- [`sum(alongAxes:keepRank:)`](mltensor/sum(alongaxes_keeprank_)~c9f724.md) — Returns the sum along the specified axes.
- [`sum(keepRank:)`](mltensor/sum(keeprank_)~5dc149.md) — Returns the sum along all axes.

### Performing a logical AND operation

- [`all(alongAxes:keepRank:)`](mltensor/all(alongaxes_keeprank_)~ddc199.md) — Computes logical AND on elements across the specified axes of a tensor where the scalar type of the tensor is expected to be Boolean.
- [`all(keepRank:)`](mltensor/all(keeprank_)~5301e2.md) — Computes logical AND on elements across all axes of a tensor where the scalar type of the tensor is expected to be Boolean.

### Performing a logical OR operation

- [`any(alongAxes:keepRank:)`](mltensor/any(alongaxes_keeprank_)~372eee.md) — Computes logical OR on elements across the specified axes of a tensor where the scalar type of the tensor is expected to be Boolean.
- [`any(keepRank:)`](mltensor/any(keeprank_)~b4eaaa.md) — Computes logical OR on elements across all dimensions of a tensor where the scalar type of the tensor is expected to be Boolean.

### Accessing the indicies

- [`argmax()`](mltensor/argmax().md) — Returns the index of the maximum value of the flattened scalars.
- [`argmax(alongAxis:keepRank:)`](mltensor/argmax(alongaxis_keeprank_)~4fbd37.md) — Returns the indices of the maximum values along the specified axis.
- [`argmin()`](mltensor/argmin().md) — Returns the index of the minimum value of the flattened scalars.
- [`argmin(alongAxis:keepRank:)`](mltensor/argmin(alongaxis_keeprank_)~85758c.md) — Returns the indices of the minimum values along the specified axis.
- [`argsort(alongAxis:descendingOrder:)`](mltensor/argsort(alongaxis_descendingorder_)~d7433a.md) — Returns the indices (or arguments) of a tensor that give its sorted order along the specified axis.

### Casting the elements

- [`cast(like:)`](mltensor/cast(like_)~00058a.md) — Casts the elements of the tensor to the scalar type of the given array.
- [`cast(to:)`](mltensor/cast(to_)~e402c1.md) — Casts the elements of the tensor to the given scalar type.

### Computing the absolute, ceiling and floor

- [`abs()`](mltensor/abs().md) — Computes the absolute of the tensor’s elements.
- [`ceil()`](mltensor/ceil().md) — Computes the ceiling of the tensor’s elements.
- [`floor()`](mltensor/floor().md) — Computes the floor of the tensor’s elements.

### Performing arithmetic operations

- [`*(_:_:)`](mltensor/_(____)~1f2dbd.md) — Computes element-wise multiplication.
- [`*=(_:_:)`](mltensor/_=(____)~ab8f7c.md) — Computes element-wise multiplication.
- [`+(_:_:)`](mltensor/+(____)~18b903.md) — Computes element-wise addition.
- [`+=(_:_:)`](mltensor/+=(____)~89f1d4.md) — Computes element-wise addition.
- [`-(_:)`](mltensor/-(__)~ec9962.md) — Returns the negation of the tensor.
- [`-(_:_:)`](mltensor/-(____)~1104cb.md) — Computes element-wise subtraction.
- [`-=(_:_:)`](mltensor/-=(____)~cf2fc6.md) — Computes element-wise subtraction.
- [`.!(_:)`](mltensor/'.!(__)~bd9072.md) — Computes logical not on the tensor’s elements.
- [`.!=(_:_:)`](mltensor/'.!=(____)~a0ef39.md) — Computes element-wise inequality between two tensors.
- [`.&(_:_:)`](mltensor/'.&(____)~2a9b36.md) — Computes element-wise logical AND where both operands are expected contain Boolean scalar elements.
- [`.==(_:_:)`](mltensor/'.==(____)~366e53.md) — Computes element-wise equality between two tensors.
- [`.>(_:_:)`](mltensor/'._(____)-3m3ro~e01f30.md) — Computes element-wise greater comparison between two tensors.
- [`.<(_:_:)`](mltensor/'._(____)-6kfoh~019e04.md) — Computes element-wise less comparison between two tensors.
- [`.|(_:_:)`](mltensor/'._(____)-7z7ks~8d36b3.md) — Computes element-wise logical OR where both operands are expected contain Boolean scalar elements.
- [`.^(_:_:)`](mltensor/'._(____)-8il7w~1e7bdb.md) — Computes element-wise logical XOR where both operands are expected contain Boolean scalar elements.
- [`.>=(_:_:)`](mltensor/'._=(____)-5qa2u~8be1f3.md) — Computes element-wise greater than or equal to comparison between two tensors.
- [`.<=(_:_:)`](mltensor/'._=(____)-otif~f9ce0a.md) — Computes element-wise less than or equal to comparison between two tensors.
- [`/(_:_:)`](mltensor/_(____)-5hhe4~674a39.md) — Computes element-wise division.
- [`%(_:_:)`](mltensor/_(____)-7cfjs~1dca2f.md) — Computes element-wise remainder of division.
- [`%=(_:_:)`](mltensor/_=(____)-3xllm~b91b23.md) — Computes element-wise remainder of division.
- [`/=(_:_:)`](mltensor/_=(____)-53k1k~6d84c3.md) — Computes element-wise multiplication.

### Applying trigonometric functions

- [`cos()`](mltensor/cos().md) — Computes the cosine of the tensor’s elements.
- [`cosh()`](mltensor/cosh().md) — Computes the hyperbolic cosine of the tensor’s elements.
- [`acos()`](mltensor/acos().md) — Computes the inverse cosine of the tensor’s elements.
- [`acosh()`](mltensor/acosh().md) — Computes the inverse hyperbolic cosine of the tensor’s elements.
- [`sin()`](mltensor/sin().md) — Computes sine of the tensor’s elements.
- [`sinh()`](mltensor/sinh().md) — Computes hyperbolic sine of the tensor’s elements.
- [`asin()`](mltensor/asin().md) — Computes the inverse sine of the tensor’s elements.
- [`asinh()`](mltensor/asinh().md) — Computes the inverse hyperbolic sine of the tensor’s elements.
- [`tan()`](mltensor/tan().md) — Computes tangent of the tensor’s elements.
- [`tanh()`](mltensor/tanh().md) — Computes hyperbolic tangent of the tensor’s elements.
- [`atan()`](mltensor/atan().md) — Computes the inverse tangent of the tensor’s elements.
- [`atanh()`](mltensor/atanh().md) — Computes the inverse hyperbolic tangent of the tensor’s elements.

### Accessing the minimum, maximum and mean

- [`min(alongAxes:keepRank:)`](mltensor/min(alongaxes_keeprank_)~405128.md) — Returns the minimum values along the specified axes.
- [`min(keepRank:)`](mltensor/min(keeprank_)~8927b1.md) — Returns the minimum value in the array.
- [`max(alongAxes:keepRank:)`](mltensor/max(alongaxes_keeprank_)~c23204.md) — Returns the maximum values along the specified axes.
- [`max(keepRank:)`](mltensor/max(keeprank_)~e18df9.md) — Returns the maximum value in the array.
- [`mean(alongAxes:keepRank:)`](mltensor/mean(alongaxes_keeprank_)~46ffce.md) — Returns the mean along the specified axes.
- [`mean(keepRank:)`](mltensor/mean(keeprank_)~a49247.md) — Returns the mean along all axes.

### Splitting the tensor

- [`split(count:alongAxis:)`](mltensor/split(count_alongaxis_)~c7366e.md) — Splits a tensor into multiple tensors. The tensor is split along dimension `axis` into `count` smaller tensors.
- [`split(sizes:alongAxis:)`](mltensor/split(sizes_alongaxis_)~9b2850.md) — Splits a tensor into multiple tensors. The tensor is split  into `sizes.shape[0]` parts.

### Resizing the tensor

- [`resized(to:method:)`](mltensor/resized(to_method_)~6f7f19.md) — Resize the tensor’s spatial dimensions to size using the specified method.
- [`MLTensor.ResizeMethod`](mltensor/resizemethod.md) — A resize algorithm.

### Padding the tensor

- [`padded(forSizes:mode:)`](mltensor/padded(forsizes_mode_)~6cb3da.md) — Returns a padded tensor according to the specified padding sizes and mode.
- [`padded(forSizes:with:)`](mltensor/padded(forsizes_with_)~1efe35.md) — Returns a tensor padded with the given constant according to the specified padding sizes.
- [`MLTensor.PaddingMode`](mltensor/paddingmode.md) — A mode that dictates how a tensor is padded.

### Replacing the tensor values

- [`replacing(atIndices:with:alongAxis:)`](mltensor/replacing(atindices_with_alongaxis_)~100ed4.md) — Replaces slices along the specified indices with the given replacement values.
- [`replacing(with:atIndices:alongAxis:)`](mltensor/replacing(with_atindices_alongaxis_)~248010.md) — Replaces slices along the specified indices with the given replacement values.
- [`replacing(with:where:)`](mltensor/replacing(with_where_)~dc4b2f.md) — Returns a new tensor replacing values from `other` with the corresponding element in `self` where the associated element in `mask` is `true`.

### Gathering slices

- [`gathering(atIndices:)`](mltensor/gathering(atindices_)~a64b7a.md) — Returns a tensor by gathering slices at the specified indices.
- [`gathering(atIndices:alongAxis:)`](mltensor/gathering(atindices_alongaxis_)~dccdc6.md) — Returns a tensor by gathering slices along the given axis at the specified indices.

### Transposing the tensor

- [`transposed()`](mltensor/transposed().md) — Permutes the tensor with dimensions permuted in reverse order.
- [`transposed(permutation:)`](mltensor/transposed(permutation_)~148432.md) — Permutes the dimensions of the tensor in the specified order.

### Unpacking the tensor

- [`unstacked(alongAxis:)`](mltensor/unstacked(alongaxis_)~76ed06.md) — Unpacks the given dimension of a rank-`R` tensor into multiple rank-`(R-1)` tensors.

### Getting the shaped representation of the tensor

- [`shapedArray(of:)`](mltensor/shapedarray(of_)~607a75.md) — Returns a materialized representation of the tensor.

### Removing dimensions from the shape of the tensor

- [`squeezingShape()`](mltensor/squeezingshape().md) — Removes all dimensions of size 1 from the shape of the tensor.
- [`squeezingShape(at:)`](mltensor/squeezingshape(at_)~fd1780.md) — Removes the specified dimensions of size 1 from the shape of the tensor.

### Accessing the product along an axes

- [`product(alongAxes:keepRank:)`](mltensor/product(alongaxes_keeprank_)~496d48.md) — Returns the product along the specified axes.
- [`product(keepRank:)`](mltensor/product(keeprank_)~789481.md) — Returns the product along all axes.

### Getting the largest values

- [`topK(_:)`](mltensor/topk(__)~1169e7.md) — Returns the *k* largest values along the last axis of the tensor.

### Clamping and concatenating

- [`clamped(to:)`](mltensor/clamped(to_)~7ee3ec.md) — Clamps all elements to the given lower and upper bounds, inclusively.
- [`concatenated(with:alongAxis:)`](mltensor/concatenated(with_alongaxis_)~a9c943.md) — Returns a concatenated tensor along the specified axis.

### Computing the cumulative value

- [`cumulativeProduct(alongAxis:)`](mltensor/cumulativeproduct(alongaxis_)~0b4a7d.md) — Computes the cumulative product along the specified axis.
- [`cumulativeSum(alongAxis:)`](mltensor/cumulativesum(alongaxis_)~9396ce.md) — Computes the cumulative sum along the specified axis.

### Computing the exponent, pow and square root

- [`exp()`](mltensor/exp().md) — Computes the natural exponent of the tensor’s elements.
- [`exp2()`](mltensor/exp2().md) — Computes the exponent with base two of the tensor’s elements.
- [`pow(_:)`](mltensor/pow(__)~923dc9.md) — Computes element-wise power of each element with `exponent`.
- [`rsqrt()`](mltensor/rsqrt().md) — Computes reverse square root of the tensor’s elements.
- [`squared()`](mltensor/squared().md) — Computes square of the tensor’s elements.
- [`squareRoot()`](mltensor/squareroot().md) — Computes square root of the tensor’s elements.
- [`log()`](mltensor/log().md) — Computes the natural logarithm of the tensor’s elements.
- [`round()`](mltensor/round().md) — Rounds the tensor’s elements.
- [`matmul(_:)`](mltensor/matmul(__)~5135e4.md) — Multiplies two tensors together using matrix multiplication.

### Accessing the extended tensor, sign and reciprocal

- [`expandingShape(at:)`](mltensor/expandingshape(at_)~fc778c.md) — Returns a shape-expanded tensor with a dimension of 1 inserted at the specified shape indices.
- [`bandPart(lowerBandCount:upperBandCount:)`](mltensor/bandpart(lowerbandcount_upperbandcount_)~1bce87.md) — Returns a new tensor with the same shape where everything outside a central band in each innermost matrix is set to zero.
- [`tiled(multiples:)`](mltensor/tiled(multiples_)~14e1b0.md) — Returns a tensor by replicating its elements multiple times.
- [`sign()`](mltensor/sign().md) — Returns the sign of the tensor’s elements.
- [`reciprocal()`](mltensor/reciprocal().md) — Computes the reciprocal of the tensor’s elements.

### Reshaping the tensor

- [`flattened()`](mltensor/flattened().md) — Reshape to a one-dimensional tensor.
- [`reshaped(to:)`](mltensor/reshaped(to_)~a2d933.md) — Reshape to the specified shape.

### Computing the softmax

- [`softmax(alongAxis:)`](mltensor/softmax(alongaxis_)~c2f95a.md) — Computes the softmax of the specified tensor along the specified axis.

### Reversing the tensor

- [`reversed(alongAxes:)`](mltensor/reversed(alongaxes_)~d110de.md) — Returns a new tensor with the specified dimensions reversed.

### Accessing a multiarray’s elements

- [`subscript(_:)`](mltensor/subscript(__)~a99b68.md)
- [`subscript(_:_:)`](mltensor/subscript(____)~16584b.md)
- [`subscript(_:_:_:)`](mltensor/subscript(______)~2f2f2d.md)
- [`subscript(_:_:_:_:)`](mltensor/subscript(________)~d2f011.md)
- [`subscript(_:_:_:_:_:)`](mltensor/subscript(__________)~c1c766.md)

### Default Implementations

- [CustomReflectable Implementations](mltensor/customreflectable-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`ExpressibleByBooleanLiteral`](../swift/expressiblebybooleanliteral.md) — A type that can be initialized with the Boolean literals `true` and `false`.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Model tensor

- [`MLTensorScalar`](mltensorscalar.md) — A type that represents the tensor scalar types supported by the framework. Don’t use this type directly.
- [`MLTensorRangeExpression`](mltensorrangeexpression.md) — A type that can be used to slice a dimension of a tensor. Don’t use this type directly.
- [`pointwiseMin(_:_:)`](pointwisemin(____)~6f5512.md) — Computes the element-wise minimum of two tensors.
- [`pointwiseMax(_:_:)`](pointwisemax(____)~1c15f5.md) — Computes the element-wise minimum between two tensors.
- [`withMLTensorComputePolicy(_:_:)`](withmltensorcomputepolicy(____)~6fb06d.md) — Calls the given closure within a task-local context using the specified compute policy to influence what compute device tensor operations are executed on.
