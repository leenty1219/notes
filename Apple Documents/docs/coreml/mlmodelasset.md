---
title: "MLModelAsset"
path: /documentation/coreml/mlmodelasset
url: https://developer.apple.com/documentation/coreml/mlmodelasset
kind: class
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MLModelAsset

*Class*

An abstraction of a compiled Core ML model asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class MLModelAsset
```

## Overview

[`MLModelAsset`](mlmodelasset.md) provides a unified interface by abstracting the compiled model representations for `.mlmodelc` files and in-memory representations.

To use an in-memory model, create an [`MLModelAsset`](mlmodelasset.md) with an in-memory model specification, then call [`load(_:configuration:completionHandler:)`](mlmodel/load(__configuration_completionhandler_)~fd1891.md).

## Topics

### Creating a model asset

- [`init(specification:)`](mlmodelasset/init(specification_)~78c996.md) — Creates a model asset from an in-memory model specification.
- [`init(specification:blobMapping:)`](mlmodelasset/init(specification_blobmapping_)~fd2680.md) — Construct a model asset from an ML Program specification by replacing blob file references with corresponding in-memory blobs.
- [`init(url:)`](mlmodelasset/init(url_)-43988~3f8a2a.md) — Constructs a ModelAsset from a compiled model URL.

### Getting function names

- [`functionNames(completionHandler:)`](mlmodelasset/functionnames(completionhandler_)~3531bc.md) — The list of function names in the model asset.

### Getting the model description

- [`modelDescription(completionHandler:)`](mlmodelasset/modeldescription(completionhandler_)~2879e6.md) — The default model descripton.
- [`modelDescription(ofFunctionNamed:completionHandler:)`](mlmodelasset/modeldescription(offunctionnamed_completionhandler_)~8320d7.md) — The model descripton for a specified function.

### Initializers

- [`init(URL:)`](mlmodelasset/init(url_)-5540m~68a85b.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Model inputs and outputs

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md) — Integrate a recurrent neural network model to process sequences of inputs.
- [`MLFeatureValue`](mlfeaturevalue.md) — A generic wrapper around an underlying value and the value’s type.
- [`MLSendableFeatureValue`](mlsendablefeaturevalue.md) — A sendable feature value.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`MLDictionaryFeatureProvider`](mldictionaryfeatureprovider.md) — A convenience wrapper for the given dictionary of data.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLArrayBatchProvider`](mlarraybatchprovider.md) — A convenience wrapper for batches of feature providers.
