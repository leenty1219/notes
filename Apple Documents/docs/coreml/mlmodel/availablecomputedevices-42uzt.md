---
title: "availableComputeDevices"
path: /documentation/coreml/mlmodel/availablecomputedevices-42uzt
url: https://developer.apple.com/documentation/coreml/mlmodel/availablecomputedevices-42uzt
kind: property
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# availableComputeDevices

*Type Property*

The list of available compute devices that the model’s prediction can use.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (class, nonatomic, copy, readonly) NSArray<id<MLComputeDeviceProtocol>> * availableComputeDevices;
```

## See Also

### Inspecting a model

- [`configuration`](configuration.md) — The configuration of the model set during initialization.
- [`modelDescription`](modeldescription.md) — Model information you use at runtime during development, which Xcode also displays in its Core ML model editor view.
- [`MLModelDescription`](../mlmodeldescription.md) — Information about a model, primarily the input and output format for each feature the model expects, and optional metadata.
- [`parameterValue(for:)`](parametervalue(for_)~8d59b5.md) — Returns a model parameter value for a key.
- [`MLParameterKey`](../mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
