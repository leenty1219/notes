---
title: "MLFeatureValue"
path: /documentation/coreml/mlfeaturevalue
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLFeatureValue

*Class*

A generic wrapper around an underlying value and the value’s type.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLFeatureValue
```

## Overview

A Core ML *feature value* wraps an underlying value and bundles it with that value’s type, which is one of the types that [`MLFeatureType`](mlfeaturetype.md) defines. Apps typically access feature values indirectly by using the methods in the wrapper class Xcode automatically generates for Core ML model files.

If your app accesses an [`MLModel`](mlmodel.md) directly, it must create and consume [`MLFeatureProvider`](mlfeatureprovider.md) instances. For each prediction, Core ML accepts a feature provider for its inputs, and generates a separate feature provider for its outputs. The input feature provider contains one `MLFeatureValue` instance per input, and the output feature provider contains one per output. See [`MLFeatureDescription`](mlfeaturedescription.md) for more information about the model input and output features.

## Topics

### Creating a feature value

- [`init(_:)`](mlfeaturevalue/init(__)~00a2b9.md) — Creates a feature value from a sendable feature value.

### Creating numeric feature values

- [`init(int64:)`](mlfeaturevalue/init(int64_)~716df6.md) — Creates a feature value that contains an integer.
- [`init(double:)`](mlfeaturevalue/init(double_)~0320ec.md) — Creates a feature value that contains a double.

### Creating string feature values

- [`init(string:)`](mlfeaturevalue/init(string_)~61b880.md) — Creates a feature value that contains a string.

### Creating multidimensional feature values

- [`init(multiArray:)`](mlfeaturevalue/init(multiarray_)~2a7c43.md) — Creates a feature value that contains a multidimensional array.
- [`init(shapedArray:)`](mlfeaturevalue/init(shapedarray_)~cd1351.md) — Creates a feature value that contains a shaped array.

### Creating collection feature values

- [`init(dictionary:)`](mlfeaturevalue/init(dictionary_)~7b3592.md) — Creates a feature value that contains a dictionary of numbers.
- [`init(sequence:)`](mlfeaturevalue/init(sequence_)~d44f44.md) — Creates a feature value that contains a sequence.

### Creating image feature values

- [`init(pixelBuffer:)`](mlfeaturevalue/init(pixelbuffer_)~baad67.md) — Creates a feature value that contains an image from a pixel buffer.
- [`init(CGImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-2zg43~1e1c4a.md) — Creates a feature value that contains an image defined by a core graphics image and its size and pixel format.
- [`init(CGImage:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_orientation_pixelswide_pixelshigh_pixelformattype_options_)-4nme0~cb7e97.md) — Creates a feature value that contains an image defined by a core graphics image and its orientation, size, and pixel format.
- [`init(CGImage:constraint:options:)`](mlfeaturevalue/init(cgimage_constraint_options_)-1j00l~b616fd.md) — Creates a feature value that contains an image defined by a core graphics image and a constraint.
- [`init(CGImage:orientation:constraint:options:)`](mlfeaturevalue/init(cgimage_orientation_constraint_options_)-87vk0~b992a3.md) — Creates a feature value that contains an image defined by a core graphics image, an orientation, and a constraint.
- [`init(imageAtURL:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageaturl_pixelswide_pixelshigh_pixelformattype_options_)~c10a7d.md) — Creates a feature value that contains an image defined by an image URL and the image’s size and pixel format.
- [`init(imageAtURL:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageaturl_orientation_pixelswide_pixelshigh_pixelformattype_options_)~70d478.md) — Creates a feature value that contains an image defined by an image URL and the image’s orientation, size, and pixel format.
- [`init(imageAtURL:constraint:options:)`](mlfeaturevalue/init(imageaturl_constraint_options_)~3924ed.md) — Creates a feature value that contains an image defined by an image URL and a constraint.
- [`init(imageAtURL:orientation:constraint:options:)`](mlfeaturevalue/init(imageaturl_orientation_constraint_options_)~078300.md) — Creates a feature value that contains an image defined by an image URL, an orientation, and a constraint.
- [`MLImageConstraint`](mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`MLFeatureValue.ImageOption`](mlfeaturevalue/imageoption.md) — The initializer options you use to crop and scale an image when creating an image feature value.

### Creating undefined feature values

- [`init(undefined:)`](mlfeaturevalue/init(undefined_)~447871.md) — Creates a feature value with a type that represents an undefined or missing value.

### Accessing the feature’s type

- [`type`](mlfeaturevalue/type.md) — The type of the feature value.

### Accessing the feature’s value

- [`isUndefined`](mlfeaturevalue/isundefined.md) — A Boolean value that indicates whether the feature value is undefined or missing.
- [`int64Value`](mlfeaturevalue/int64value.md) — The underlying integer of the feature value.
- [`doubleValue`](mlfeaturevalue/doublevalue.md) — The underlying double of the feature value.
- [`stringValue`](mlfeaturevalue/stringvalue.md) — The underlying string of the feature value.
- [`imageBufferValue`](mlfeaturevalue/imagebuffervalue.md) — The underlying image of the feature value as a pixel buffer.
- [`shapedArrayValue(of:)`](mlfeaturevalue/shapedarrayvalue(of_)~c20e49.md) — Returns the underlying shaped array of the feature value.
- [`multiArrayValue`](mlfeaturevalue/multiarrayvalue.md) — The underlying multiarray of the feature value.
- [`sequenceValue`](mlfeaturevalue/sequencevalue.md) — The underlying sequence of the feature value.
- [`dictionaryValue`](mlfeaturevalue/dictionaryvalue.md) — The underlying dictionary of the feature value.

### Comparing feature values

- [`isEqual(to:)`](mlfeaturevalue/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a feature value is equal to another.

### Supporting types

- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MLMultiArray`](mlmultiarray.md) — A machine learning collection type that stores numeric values in an array with multiple dimensions.
- [`MLSequence`](mlsequence.md) — A machine learning collection type that stores a series of strings or integers.

### Initializers

- [`init(cgImage:constraint:options:)`](mlfeaturevalue/init(cgimage_constraint_options_)-30mu4~1b96ed.md) — Construct image feature value from CGImage, using the size and type information required by feature description (orientation is assumed to be kCGImagePropertyOrientationUp)
- [`init(cgImage:orientation:constraint:options:)`](mlfeaturevalue/init(cgimage_orientation_constraint_options_)-1djlw~814d2a.md) — Construct image feature value from CGImage w/ specified orientation, using the size and type information required by feature description
- [`init(cgImage:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_orientation_pixelswide_pixelshigh_pixelformattype_options_)-8i6j0~b78842.md) — Construct image feature value from CGImage w/ specified orientation
- [`init(cgImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-1pdp4~b4bdab.md) — Construct image feature value from CGImage (orientation is assumed to be kCGImagePropertyOrientationUp)
- [`init(coder:)`](mlfeaturevalue/init(coder_)~4dd5ba.md)
- [`init(imageAt:constraint:options:)`](mlfeaturevalue/init(imageat_constraint_options_)~a1aff2.md) — Construct image feature value from an image on disk, using a model specified image constraint. Orientation is read from Exif if avaiable
- [`init(imageAt:orientation:constraint:options:)`](mlfeaturevalue/init(imageat_orientation_constraint_options_)~1b9f06.md) — Construct image feature value from an image on disk using a model specified image constraint. The passed in orientation supersedes any in the file
- [`init(imageAt:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageat_orientation_pixelswide_pixelshigh_pixelformattype_options_)~052021.md) — Construct image feature value from an image on disk. The passed in orientation supersedes any in the file
- [`init(imageAt:pixelsWide:pixelsHigh:pixelFormatType:options:)`](mlfeaturevalue/init(imageat_pixelswide_pixelshigh_pixelformattype_options_)~f48ae0.md) — Construct image feature value from an image on disk. Orientation is read from Exif if avaiable

### Default Implementations

- [MLFeatureValue Implementations](mlfeaturevalue/mlfeaturevalue-implementations.md)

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
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Model inputs and outputs

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md) — Integrate a recurrent neural network model to process sequences of inputs.
- [`MLSendableFeatureValue`](mlsendablefeaturevalue.md) — A sendable feature value.
- [`MLFeatureProvider`](mlfeatureprovider.md) — An interface that represents a collection of values for either a model’s input or its output.
- [`MLDictionaryFeatureProvider`](mldictionaryfeatureprovider.md) — A convenience wrapper for the given dictionary of data.
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLArrayBatchProvider`](mlarraybatchprovider.md) — A convenience wrapper for batches of feature providers.
- [`MLModelAsset`](mlmodelasset.md) — An abstraction of a compiled Core ML model asset.
