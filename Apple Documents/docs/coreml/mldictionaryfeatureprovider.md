---
title: "MLDictionaryFeatureProvider"
path: /documentation/coreml/mldictionaryfeatureprovider
url: https://developer.apple.com/documentation/coreml/mldictionaryfeatureprovider
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLDictionaryFeatureProvider

*Class*

A convenience wrapper for the given dictionary of data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLDictionaryFeatureProvider
```

## Overview

If your input data is stored in a dictionary, consider this type of [`MLFeatureProvider`](mlfeatureprovider.md) that is backed by a dictionary. It is a convenience interface, saving you the trouble of iterating through the dictionary to assign all of its values.

## Topics

### Creating the provider

- [`init(dictionary:)`](mldictionaryfeatureprovider/init(dictionary_)~7b3592.md) — Creates the feature provider based on a dictionary.

### Accessing the features

- [`subscript(_:)`](mldictionaryfeatureprovider/subscript(__)~a99b68.md) — Subscript interface for the feature provider to pass through to the dictionary.
- [`dictionary`](mldictionaryfeatureprovider/dictionary.md) — The backing dictionary.

### Initializers

- [`init(coder:)`](mldictionaryfeatureprovider/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSFastEnumeration`](../foundation/nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Model inputs and outputs

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md) — Integrate a recurrent neural network model to process sequences of inputs.
- [`MLFeatureValue`](mlfeaturevalue.md) — A generic wrapper around an underlying value and the value’s type.
- [`MLSendableFeatureValue`](mlsendablefeaturevalue.md) — A sendable feature value.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLArrayBatchProvider`](mlarraybatchprovider.md) — A convenience wrapper for batches of feature providers.
- [`MLModelAsset`](mlmodelasset.md) — An abstraction of a compiled Core ML model asset.
