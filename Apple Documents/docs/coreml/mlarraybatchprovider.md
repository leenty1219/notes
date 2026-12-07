---
title: "MLArrayBatchProvider"
path: /documentation/coreml/mlarraybatchprovider
url: https://developer.apple.com/documentation/coreml/mlarraybatchprovider
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLArrayBatchProvider

*Class*

A convenience wrapper for batches of feature providers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLArrayBatchProvider
```

## Overview

This batch provider supports an array of feature providers or a dictionary of arrays of feature values.

## Topics

### Creating a batch provider

- [`init(array:)`](mlarraybatchprovider/init(array_)~c3ba9b.md) — Creates the batch provider based on the array of feature providers.
- [`init(dictionary:)`](mlarraybatchprovider/init(dictionary_)~7b3592.md) — Creates a batch provider based on feature names and their associated arrays of data.

### Accessing the feature providers

- [`array`](mlarraybatchprovider/array.md) — The array of feature providers.

### Initializers

- [`init(featureProviderArray:)`](mlarraybatchprovider/init(featureproviderarray_)~c57f57.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Model inputs and outputs

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md) — Integrate a recurrent neural network model to process sequences of inputs.
- [`MLFeatureValue`](mlfeaturevalue.md) — A generic wrapper around an underlying value and the value’s type.
- [`MLSendableFeatureValue`](mlsendablefeaturevalue.md) — A sendable feature value.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`MLDictionaryFeatureProvider`](mldictionaryfeatureprovider.md) — A convenience wrapper for the given dictionary of data.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLModelAsset`](mlmodelasset.md) — An abstraction of a compiled Core ML model asset.
