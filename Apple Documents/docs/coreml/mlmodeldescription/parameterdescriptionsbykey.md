---
title: "parameterDescriptionsByKey"
path: /documentation/coreml/mlmodeldescription/parameterdescriptionsbykey
url: https://developer.apple.com/documentation/coreml/mlmodeldescription/parameterdescriptionsbykey
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# parameterDescriptionsByKey

*Instance Property*

A dictionary of the descriptions for the model’s parameters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var parameterDescriptionsByKey: [MLParameterKey : MLParameterDescription] { get }
```

## See Also

### Accessing update descriptions

- [`isUpdatable`](isupdatable.md) — A Boolean value that indicates whether you can update the model with additional training.
- [`trainingInputDescriptionsByName`](traininginputdescriptionsbyname.md) — A dictionary of the training input feature descriptions, which the model keys by the input’s name.
- [`MLParameterDescription`](../mlparameterdescription.md) — A description of a model parameter that includes a default value and a constraint, if applicable.
