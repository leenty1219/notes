---
title: "sign()"
path: /documentation/coreml/mltensor/sign()
url: https://developer.apple.com/documentation/coreml/mltensor/sign()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# sign()

*Instance Method*

Returns the sign of the tensor’s elements.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func sign() -> MLTensor
```

## Discussion

This operation returns `1.0` if the correspnding element is greater than `0`, `-1.0` if it is less than `0`, `-0.0` if it is equal to `-0.0`, and `+0.0` if it is equal to `+0.0`.

## See Also

### Accessing the extended tensor, sign and reciprocal

- [`expandingShape(at:)`](expandingshape(at_)~fc778c.md) — Returns a shape-expanded tensor with a dimension of 1 inserted at the specified shape indices.
- [`bandPart(lowerBandCount:upperBandCount:)`](bandpart(lowerbandcount_upperbandcount_)~1bce87.md) — Returns a new tensor with the same shape where everything outside a central band in each innermost matrix is set to zero.
- [`tiled(multiples:)`](tiled(multiples_)~14e1b0.md) — Returns a tensor by replicating its elements multiple times.
- [`reciprocal()`](reciprocal().md) — Computes the reciprocal of the tensor’s elements.
