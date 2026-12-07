---
title: "reciprocal()"
path: /documentation/coreml/mltensor/reciprocal()
url: https://developer.apple.com/documentation/coreml/mltensor/reciprocal()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# reciprocal()

*Instance Method*

Computes the reciprocal of the tensor’s elements.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func reciprocal() -> MLTensor
```

## See Also

### Accessing the extended tensor, sign and reciprocal

- [`expandingShape(at:)`](expandingshape(at_)~fc778c.md) — Returns a shape-expanded tensor with a dimension of 1 inserted at the specified shape indices.
- [`bandPart(lowerBandCount:upperBandCount:)`](bandpart(lowerbandcount_upperbandcount_)~1bce87.md) — Returns a new tensor with the same shape where everything outside a central band in each innermost matrix is set to zero.
- [`tiled(multiples:)`](tiled(multiples_)~14e1b0.md) — Returns a tensor by replicating its elements multiple times.
- [`sign()`](sign().md) — Returns the sign of the tensor’s elements.
