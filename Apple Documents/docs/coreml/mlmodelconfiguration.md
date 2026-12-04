---
title: "MLModelConfiguration"
path: /documentation/coreml/mlmodelconfiguration
url: https://developer.apple.com/documentation/coreml/mlmodelconfiguration
kind: class
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLModelConfiguration

*Class*

The settings for creating or updating a machine learning model.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
class MLModelConfiguration
```

## Overview

Use a model configuration to:

- Set or override model parameters.
- Designate which device the model uses to make predictions, such as a GPU.
- Restrict the model to use a specific computational device category, such as a CPU.

You typically use a model configuration instance to configure an [`MLModel`](mlmodel.md) instance as you create it with [`init(contentsOf:configuration:)`](mlmodel/init(contentsof_configuration_)~ae9b97.md) or create an [`MLUpdateTask`](mlupdatetask.md). See [Personalizing a Model with On-Device Updates](personalizing-a-model-with-on-device-updates.md).

Configure your model parameters by setting values for each relevant [`MLParameterKey`](mlparameterkey.md) in the [`parameters`](mlmodelconfiguration/parameters.md) property.

## Topics

### Configuring model parameters

- [`functionName`](mlmodelconfiguration/functionname.md) — Function name that `MLModel` will use.
- [`modelDisplayName`](mlmodelconfiguration/modeldisplayname.md) — A human readable name of a model for display purposes.
- [`parameters`](mlmodelconfiguration/parameters.md) — A dictionary of configuration settings your app can override when loading a model.
- [`MLParameterKey`](mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.

### Configuring GPU usage

- [`preferredMetalDevice`](mlmodelconfiguration/preferredmetaldevice.md) — The metal device you prefer this model use to make predictions (inference) and update the model.
- [`allowLowPrecisionAccumulationOnGPU`](mlmodelconfiguration/allowlowprecisionaccumulationongpu.md) — A Boolean value that determines whether to allow low-precision accumulation on a GPU.

### Allowing access to processing units

- [`computeUnits`](mlmodelconfiguration/computeunits.md) — The processing unit or units the model uses to make predictions.
- [`MLComputeUnits`](mlcomputeunits.md) — The set of processing-unit configurations the model can use to make predictions.

### Getting optimization hints

- [`optimizationHints`](mlmodelconfiguration/optimizationhints-1oq0g.md) — A group of hints for CoreML to optimize

### Initializers

- [`init(coder:)`](mlmodelconfiguration/init(coder_)~4dd5ba.md)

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

### Supporting types

- [`MLOptimizationHints`](mloptimizationhints-swift.struct.md)
- [`MLKey`](mlkey.md) — An abstract base class for machine learning key types.
