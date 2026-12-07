---
title: "MLCustomModel"
path: /documentation/coreml/mlcustommodel
url: https://developer.apple.com/documentation/coreml/mlcustommodel
kind: protocol
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# MLCustomModel

*Protocol*

An interface that defines the behavior of a custom model.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
protocol MLCustomModel
```

## Overview

To integrate your custom model with Core ML, adopt the [`MLCustomModel`](mlcustommodel.md) protocol in the implementation of your custom model. If you use a Swift class for your custom implementation, make it accessible to Core ML by using the `@objc(`*name*`)` attribute.

```swift
@objc(MyCustomModel)
class MyCustomModel: NSObject, MLCustomModel {
  ...
}
```

This defines the Objective-C name for the class, which Core ML needs to access your custom class’s implementation.

## Topics

### Creating the model

- [`init(modelDescription:parameters:)`](mlcustommodel/init(modeldescription_parameters_)~668c1d.md) — Creates a custom model with the given description and parameters.

### Making predictions

- [`prediction(from:options:)`](mlcustommodel/prediction(from_options_)~ac495e.md) — Predicts output values from the given input features.
- [`predictions(from:options:)`](mlcustommodel/predictions(from_options_)~f69c6d.md) — Predicts output values from the given batch of input features.

### Initializers

- [`init(modelDescription:parameterDictionary:)`](mlcustommodel/init(modeldescription_parameterdictionary_)~0c28d5.md)
