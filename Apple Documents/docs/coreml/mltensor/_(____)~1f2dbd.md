---
title: "*(_:_:)"
path: /documentation/coreml/mltensor/*(_:_:)
url: https://developer.apple.com/documentation/coreml/mltensor/*(_:_:)
kind: op
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# *(_:_:)

*Operator*

Computes element-wise multiplication.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static func * (lhs: MLTensor, rhs: MLTensor) -> MLTensor
```

## Discussion

Shapes must be broadcastable, where the broadcasted shape becomes the shape of the output.

## See Also

### Performing arithmetic operations

- [`*=(_:_:)`](_=(____)~ab8f7c.md) — Computes element-wise multiplication.
- [`+(_:_:)`](+(____)~18b903.md) — Computes element-wise addition.
- [`+=(_:_:)`](+=(____)~89f1d4.md) — Computes element-wise addition.
- [`-(_:)`](-(__)~ec9962.md) — Returns the negation of the tensor.
- [`-(_:_:)`](-(____)~1104cb.md) — Computes element-wise subtraction.
- [`-=(_:_:)`](-=(____)~cf2fc6.md) — Computes element-wise subtraction.
- [`.!(_:)`]('.!(__)~bd9072.md) — Computes logical not on the tensor’s elements.
- [`.!=(_:_:)`]('.!=(____)~a0ef39.md) — Computes element-wise inequality between two tensors.
- [`.&(_:_:)`]('.&(____)~2a9b36.md) — Computes element-wise logical AND where both operands are expected contain Boolean scalar elements.
- [`.==(_:_:)`]('.==(____)~366e53.md) — Computes element-wise equality between two tensors.
- [`.>(_:_:)`]('._(____)-3m3ro~e01f30.md) — Computes element-wise greater comparison between two tensors.
- [`.<(_:_:)`]('._(____)-6kfoh~019e04.md) — Computes element-wise less comparison between two tensors.
- [`.|(_:_:)`]('._(____)-7z7ks~8d36b3.md) — Computes element-wise logical OR where both operands are expected contain Boolean scalar elements.
- [`.^(_:_:)`]('._(____)-8il7w~1e7bdb.md) — Computes element-wise logical XOR where both operands are expected contain Boolean scalar elements.
- [`.>=(_:_:)`]('._=(____)-5qa2u~8be1f3.md) — Computes element-wise greater than or equal to comparison between two tensors.
