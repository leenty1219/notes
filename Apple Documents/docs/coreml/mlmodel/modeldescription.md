---
title: "modelDescription"
path: /documentation/coreml/mlmodel/modeldescription
url: https://developer.apple.com/documentation/coreml/mlmodel/modeldescription
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# modelDescription

*Instance Property*

Model information you use at runtime during development, which Xcode also displays in its Core ML model editor view.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var modelDescription: MLModelDescription { get }
```

## See Also

### Inspecting a model

- [`availableComputeDevices`](availablecomputedevices-6klyt.md) — The list of available compute devices that the model’s prediction methods use.
- [`configuration`](configuration.md) — The configuration of the model set during initialization.
- [`MLModelDescription`](../mlmodeldescription.md) — Information about a model, primarily the input and output format for each feature the model expects, and optional metadata.
- [`parameterValue(for:)`](parametervalue(for_)~8d59b5.md) — Returns a model parameter value for a key.
- [`MLParameterKey`](../mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
