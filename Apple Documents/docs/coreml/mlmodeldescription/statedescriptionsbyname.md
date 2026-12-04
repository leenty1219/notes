---
title: "stateDescriptionsByName"
path: /documentation/coreml/mlmodeldescription/statedescriptionsbyname
url: https://developer.apple.com/documentation/coreml/mlmodeldescription/statedescriptionsbyname
kind: property
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# stateDescriptionsByName

*Instance Property*

Description of the state features.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var stateDescriptionsByName: [String : MLFeatureDescription] { get }
```

## See Also

### Accessing feature descriptions

- [`inputDescriptionsByName`](inputdescriptionsbyname.md) — A dictionary of input feature descriptions, which the model keys by the input’s name.
- [`outputDescriptionsByName`](outputdescriptionsbyname.md) — A dictionary of output feature descriptions, which the model keys by the output’s name.
- [`MLFeatureDescription`](../mlfeaturedescription.md) — The name, type, and constraints of an input or output feature.
