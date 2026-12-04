---
title: "prediction(from:options:)"
path: /documentation/coreml/mlcustommodel/prediction(from:options:)
url: https://developer.apple.com/documentation/coreml/mlcustommodel/prediction(from:options:)
kind: method
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# prediction(from:options:)

*Instance Method*

Predicts output values from the given input features.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func prediction(from input: any MLFeatureProvider, options: MLPredictionOptions) throws -> any MLFeatureProvider
```

## Parameters

- `input`: The feature values the models needs to make its prediction.
- `options`: The options to be applied to the prediction.

## Return Value

A feature provider that represents the model’s prediction.

## See Also

### Making predictions

- [`predictions(from:options:)`](predictions(from_options_)~f69c6d.md) — Predicts output values from the given batch of input features.
