---
title: "MLMultiArrayShapeConstraint"
path: /documentation/coreml/mlmultiarrayshapeconstraint
url: https://developer.apple.com/documentation/coreml/mlmultiarrayshapeconstraint
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLMultiArrayShapeConstraint

*Class*

The lists of shapes or ranges of shapes that constrain a multiarray feature.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLMultiArrayShapeConstraint
```

## Topics

### Accessing the Constraints

- [`enumeratedShapes`](mlmultiarrayshapeconstraint/enumeratedshapes.md) — Array of allowed shapes for a multiarray feature.
- [`sizeRangeForDimension`](mlmultiarrayshapeconstraint/sizerangefordimension.md) — The allowable range for a dimention of the multiarray.
- [`type`](mlmultiarrayshapeconstraint/type.md) — The type of the shape constraint.
- [`MLMultiArrayShapeConstraintType`](mlmultiarrayshapeconstrainttype.md) — The possible types of shape constraints.

### Initializers

- [`init(coder:)`](mlmultiarrayshapeconstraint/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Accessing the Constraints

- [`shape`](mlmultiarrayconstraint/shape.md) — The shape of the multi array.
- [`dataType`](mlmultiarrayconstraint/datatype.md) — The type for the multi array.
- [`shapeConstraint`](mlmultiarrayconstraint/shapeconstraint.md) — The constraint on the shape of the multiarray.
