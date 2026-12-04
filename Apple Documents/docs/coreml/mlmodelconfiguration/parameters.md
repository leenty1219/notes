---
title: "parameters"
path: /documentation/coreml/mlmodelconfiguration/parameters
url: https://developer.apple.com/documentation/coreml/mlmodelconfiguration/parameters
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# parameters

*Instance Property*

A dictionary of configuration settings your app can override when loading a model.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var parameters: [MLParameterKey : Any]? { get set }
```

## See Also

### Configuring model parameters

- [`functionName`](functionname.md) — Function name that `MLModel` will use.
- [`modelDisplayName`](modeldisplayname.md) — A human readable name of a model for display purposes.
- [`MLParameterKey`](../mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
