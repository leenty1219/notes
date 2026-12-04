---
title: "MLMultiArrayShapeConstraintType"
path: /documentation/coreml/mlmultiarrayshapeconstrainttype
url: https://developer.apple.com/documentation/coreml/mlmultiarrayshapeconstrainttype
kind: enum
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLMultiArrayShapeConstraintType

*Enumeration*

The possible types of shape constraints.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum MLMultiArrayShapeConstraintType
```

## Topics

### Constraint types

- [`MLMultiArrayShapeConstraintType.enumerated`](mlmultiarrayshapeconstrainttype/enumerated.md) — The constraint is an array of allowed shapes.
- [`MLMultiArrayShapeConstraintType.range`](mlmultiarrayshapeconstrainttype/range.md) — The constraint is a set of ranges allowed for the array shape.
- [`MLMultiArrayShapeConstraintType.unspecified`](mlmultiarrayshapeconstrainttype/unspecified.md) — The constraint type is undefined.

### Creating a constraint type

- [`init(rawValue:)`](mlmultiarrayshapeconstrainttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Constraints

- [`enumeratedShapes`](mlmultiarrayshapeconstraint/enumeratedshapes.md) — Array of allowed shapes for a multiarray feature.
- [`sizeRangeForDimension`](mlmultiarrayshapeconstraint/sizerangefordimension.md) — The allowable range for a dimention of the multiarray.
- [`type`](mlmultiarrayshapeconstraint/type.md) — The type of the shape constraint.
