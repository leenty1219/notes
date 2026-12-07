---
title: "MLSendableFeatureValue"
path: /documentation/coreml/mlsendablefeaturevalue
url: https://developer.apple.com/documentation/coreml/mlsendablefeaturevalue
kind: struct
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLSendableFeatureValue

*Structure*

A sendable feature value.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct MLSendableFeatureValue
```

## Overview

This version of feature value is similar to [`MLFeatureValue`](mlfeaturevalue.md) but it can be passed across concurrency domains. Once in the target concurrency domain, you can then convert it to a [`MLFeatureValue`](mlfeaturevalue.md).

## Topics

### Creating a sendable feature value

- [`init(_:)`](mlsendablefeaturevalue/init(__)~00a2b9.md) — Creates a feature value containing a double-precision floating-point value.
- [`init(undefined:)`](mlsendablefeaturevalue/init(undefined_)~447871.md) — Creates an undefined feature value of a specific type.

### Accessing the values

- [`doubleValue`](mlsendablefeaturevalue/doublevalue.md) — The double-precision floating-point value, if the contained value is a double.
- [`float16Value`](mlsendablefeaturevalue/float16value.md) — The 16-bit floating-point value, if the contained value is a 16-bit float.
- [`floatValue`](mlsendablefeaturevalue/floatvalue.md) — The single-precision floating-point value, if the contained value is a float.
- [`integerDictionaryValue`](mlsendablefeaturevalue/integerdictionaryvalue.md) — The integer dictionary value, if the contained value is a dictionary of integers to numbers.
- [`integerValue`](mlsendablefeaturevalue/integervalue.md) — The integer value, if the contained value is an integer.
- [`isScalar`](mlsendablefeaturevalue/isscalar.md) — A Boolean value indicating whether the value is a single number.
- [`isShapedArray`](mlsendablefeaturevalue/isshapedarray.md) — A Boolean value indicating whether the value is a shaped array.
- [`isUndefined`](mlsendablefeaturevalue/isundefined.md) — A Boolean value indicating whether the value is missing or undefined.
- [`stringArrayValue`](mlsendablefeaturevalue/stringarrayvalue.md) — The string array value, if the contained value is an array of string.
- [`stringDictionaryValue`](mlsendablefeaturevalue/stringdictionaryvalue.md) — The string dictionary value, if the contained value is a dictionary of strings to numbers.
- [`stringValue`](mlsendablefeaturevalue/stringvalue.md) — The string value, if the contained value is a string.
- [`type`](mlsendablefeaturevalue/type.md) — The type of value.

### Getting the shaped array value

- [`shapedArrayValue(of:)`](mlsendablefeaturevalue/shapedarrayvalue(of_)~c20e49.md) — Returns the shaped array value, if the contained value is a shaped array of the specified type.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Model inputs and outputs

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md) — Integrate a recurrent neural network model to process sequences of inputs.
- [`MLFeatureValue`](mlfeaturevalue.md) — A generic wrapper around an underlying value and the value’s type.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`MLDictionaryFeatureProvider`](mldictionaryfeatureprovider.md) — A convenience wrapper for the given dictionary of data.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLArrayBatchProvider`](mlarraybatchprovider.md) — A convenience wrapper for batches of feature providers.
- [`MLModelAsset`](mlmodelasset.md) — An abstraction of a compiled Core ML model asset.
