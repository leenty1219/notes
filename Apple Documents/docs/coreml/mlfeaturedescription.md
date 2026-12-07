---
title: "MLFeatureDescription"
path: /documentation/coreml/mlfeaturedescription
url: https://developer.apple.com/documentation/coreml/mlfeaturedescription
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLFeatureDescription

*Class*

The name, type, and constraints of an input or output feature.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLFeatureDescription
```

## Overview

In Core ML, a *feature* is a single input or output of a model. A model can have any number of *input features* or *output features*. Each feature has a name and a value type, which are defined in the feature’s `MLFeatureDescription`. Model authors use feature descriptions to help developers integrate their model properly. Each `MLFeatureDescription` instance has read-only properties that indicate the feature’s name, its type, and whether it’s optional.

For examples of features, see [Integrating a Core ML Model into Your App](integrating-a-core-ml-model-into-your-app.md). Note the three input features named `solarPanels`, `greenhouses`, and `size`, and the output feature is named `price`. All four features are of type `Double`.

An `MLFeatureDescription` may also include constraints, which specify the limitations of the model’s input and output features. For each input feature, the constraints describe what values the model expects from your app. For each output feature, the constraints describe what values your app should expect from the model. You can also write code to inspect these descriptions before using the model in your app.

## Topics

### Inspecting a feature

- [`name`](mlfeaturedescription/name.md) — The name of this feature.
- [`type`](mlfeaturedescription/type.md) — The type of this feature.
- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`isOptional`](mlfeaturedescription/isoptional.md) — A Boolean value that indicates whether this feature is optional.

### Checking for validity

- [`isAllowedValue(_:)`](mlfeaturedescription/isallowedvalue(__)~4962c4.md) — Checks whether the model will accept an input feature value.

### Accessing feature constraints

- [`stateConstraint`](mlfeaturedescription/stateconstraint.md) — The state feature value constraint.
- [`imageConstraint`](mlfeaturedescription/imageconstraint.md) — The size and format constraints for an image feature.
- [`MLImageConstraint`](mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`dictionaryConstraint`](mlfeaturedescription/dictionaryconstraint.md) — The constraint for a dictionary feature.
- [`MLDictionaryConstraint`](mldictionaryconstraint.md) — The constraint on the keys for a dictionary feature.
- [`multiArrayConstraint`](mlfeaturedescription/multiarrayconstraint.md) — The constraints on a multidimensional array feature.
- [`MLMultiArrayConstraint`](mlmultiarrayconstraint.md) — The shape and data type constraints for a multidimensional array feature.
- [`sequenceConstraint`](mlfeaturedescription/sequenceconstraint.md) — The constraints for a sequence feature.
- [`MLSequenceConstraint`](mlsequenceconstraint.md) — The constraints for a sequence feature.

### Initializers

- [`init(coder:)`](mlfeaturedescription/init(coder_)~4dd5ba.md)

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

### Accessing feature descriptions

- [`stateDescriptionsByName`](mlmodeldescription/statedescriptionsbyname.md) — Description of the state features.
- [`inputDescriptionsByName`](mlmodeldescription/inputdescriptionsbyname.md) — A dictionary of input feature descriptions, which the model keys by the input’s name.
- [`outputDescriptionsByName`](mlmodeldescription/outputdescriptionsbyname.md) — A dictionary of output feature descriptions, which the model keys by the output’s name.
