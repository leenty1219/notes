---
title: "init(modelDescription:parameters:)"
path: /documentation/coreml/mlcustommodel/init(modeldescription:parameters:)
url: https://developer.apple.com/documentation/coreml/mlcustommodel/init(modeldescription:parameters:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(modelDescription:parameters:)

*Initializer*

Creates a custom model with the given description and parameters.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
init(modelDescription: MLModelDescription, parameters: [String : Any]) throws
```

## Parameters

- `modelDescription`: A description of the model.
- `parameters`: The parameters for configuring the model.
