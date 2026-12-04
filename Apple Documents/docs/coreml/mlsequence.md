---
title: "MLSequence"
path: /documentation/coreml/mlsequence
url: https://developer.apple.com/documentation/coreml/mlsequence
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLSequence

*Class*

A machine learning collection type that stores a series of strings or integers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLSequence
```

## Overview

A sequence stores a series of integers or strings of any length as the underlying type of an `MLFeatureValue`. Some classifier models — typically natural language models, such as an [`NLTagger`](../naturallanguage/nltagger.md) — produce an [`MLSequence`](mlsequence.md) feature value from their output features.

## Topics

### Creating a sequence

- [`init(strings:)`](mlsequence/init(strings_)~dcbd56.md) — Creates a sequence of strings from a string array.
- [`init(int64s:)`](mlsequence/init(int64s_)~1e26b7.md) — Creates a sequence of integers from an array of numbers.
- [`init(empty:)`](mlsequence/init(empty_)~b087b7.md) — Creates an empty sequence of strings or integers.

### Identifying the sequence’s element type

- [`type`](mlsequence/type.md) — The underlying type of the sequence’s elements.

### Retrieving the Sequence’s Values

- [`stringValues`](mlsequence/stringvalues.md) — An array of strings in the sequence.
- [`int64Values`](mlsequence/int64values.md) — An array of 64-bit integers in the sequence.

### Initializers

- [`init(coder:)`](mlsequence/init(coder_)~4dd5ba.md)
- [`init(int64Array:)`](mlsequence/init(int64array_)~3154ea.md)
- [`init(stringArray:)`](mlsequence/init(stringarray_)~fb7bd6.md)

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

### Supporting types

- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MLMultiArray`](mlmultiarray.md) — A machine learning collection type that stores numeric values in an array with multiple dimensions.
