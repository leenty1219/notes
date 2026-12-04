---
title: "MLSequenceConstraint"
path: /documentation/coreml/mlsequenceconstraint
url: https://developer.apple.com/documentation/coreml/mlsequenceconstraint
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLSequenceConstraint

*Class*

The constraints for a sequence feature.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLSequenceConstraint
```

## Topics

### Accessing the constraints

- [`valueDescription`](mlsequenceconstraint/valuedescription.md) — The description that all sequence elements must match.
- [`countRange`](mlsequenceconstraint/countrange.md) — The range of values allowed for the sequence’s length.

### Initializers

- [`init(coder:)`](mlsequenceconstraint/init(coder_)~4dd5ba.md)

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

### Accessing feature constraints

- [`stateConstraint`](mlfeaturedescription/stateconstraint.md) — The state feature value constraint.
- [`imageConstraint`](mlfeaturedescription/imageconstraint.md) — The size and format constraints for an image feature.
- [`MLImageConstraint`](mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`dictionaryConstraint`](mlfeaturedescription/dictionaryconstraint.md) — The constraint for a dictionary feature.
- [`MLDictionaryConstraint`](mldictionaryconstraint.md) — The constraint on the keys for a dictionary feature.
- [`multiArrayConstraint`](mlfeaturedescription/multiarrayconstraint.md) — The constraints on a multidimensional array feature.
- [`MLMultiArrayConstraint`](mlmultiarrayconstraint.md) — The shape and data type constraints for a multidimensional array feature.
- [`sequenceConstraint`](mlfeaturedescription/sequenceconstraint.md) — The constraints for a sequence feature.
