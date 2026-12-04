---
title: "MLModelDescription"
path: /documentation/coreml/mlmodeldescription
url: https://developer.apple.com/documentation/coreml/mlmodeldescription
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLModelDescription

*Class*

Information about a model, primarily the input and output format for each feature the model expects, and optional metadata.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLModelDescription
```

## Topics

### Accessing feature descriptions

- [`stateDescriptionsByName`](mlmodeldescription/statedescriptionsbyname.md) — Description of the state features.
- [`inputDescriptionsByName`](mlmodeldescription/inputdescriptionsbyname.md) — A dictionary of input feature descriptions, which the model keys by the input’s name.
- [`outputDescriptionsByName`](mlmodeldescription/outputdescriptionsbyname.md) — A dictionary of output feature descriptions, which the model keys by the output’s name.
- [`MLFeatureDescription`](mlfeaturedescription.md) — The name, type, and constraints of an input or output feature.

### Accessing metadata

- [`classLabels`](mlmodeldescription/classlabels.md) — An array of labels, which can be either strings or a numbers, for classifier models.
- [`metadata`](mlmodeldescription/metadata.md) — A dictionary of the model’s creation information, such as its description, author, version, and license.
- [`MLModelMetadataKey`](mlmodelmetadatakey.md) — The set of keys the model uses to store values in its metadata dictionary.

### Accessing prediction names

- [`predictedFeatureName`](mlmodeldescription/predictedfeaturename.md) — The name of the primary prediction feature output description.
- [`predictedProbabilitiesName`](mlmodeldescription/predictedprobabilitiesname.md) — The name of the feature output description for all probabilities of a prediction.

### Accessing update descriptions

- [`isUpdatable`](mlmodeldescription/isupdatable.md) — A Boolean value that indicates whether you can update the model with additional training.
- [`trainingInputDescriptionsByName`](mlmodeldescription/traininginputdescriptionsbyname.md) — A dictionary of the training input feature descriptions, which the model keys by the input’s name.
- [`parameterDescriptionsByKey`](mlmodeldescription/parameterdescriptionsbykey.md) — A dictionary of the descriptions for the model’s parameters.
- [`MLParameterDescription`](mlparameterdescription.md) — A description of a model parameter that includes a default value and a constraint, if applicable.

### Initializers

- [`init(coder:)`](mlmodeldescription/init(coder_)~4dd5ba.md)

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

### Inspecting a model

- [`availableComputeDevices`](mlmodel/availablecomputedevices-6klyt.md) — The list of available compute devices that the model’s prediction methods use.
- [`configuration`](mlmodel/configuration.md) — The configuration of the model set during initialization.
- [`modelDescription`](mlmodel/modeldescription.md) — Model information you use at runtime during development, which Xcode also displays in its Core ML model editor view.
- [`parameterValue(for:)`](mlmodel/parametervalue(for_)~8d59b5.md) — Returns a model parameter value for a key.
- [`MLParameterKey`](mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
