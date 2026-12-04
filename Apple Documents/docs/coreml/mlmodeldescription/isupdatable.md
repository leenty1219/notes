---
title: "isUpdatable"
path: /documentation/coreml/mlmodeldescription/isupdatable
url: https://developer.apple.com/documentation/coreml/mlmodeldescription/isupdatable
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# isUpdatable

*Instance Property*

A Boolean value that indicates whether you can update the model with additional training.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isUpdatable: Bool { get }
```

## See Also

### Accessing update descriptions

- [`trainingInputDescriptionsByName`](traininginputdescriptionsbyname.md) — A dictionary of the training input feature descriptions, which the model keys by the input’s name.
- [`parameterDescriptionsByKey`](parameterdescriptionsbykey.md) — A dictionary of the descriptions for the model’s parameters.
- [`MLParameterDescription`](../mlparameterdescription.md) — A description of a model parameter that includes a default value and a constraint, if applicable.
