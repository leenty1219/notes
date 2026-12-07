---
title: "predictions(from:options:)"
path: /documentation/coreml/mlcustommodel/predictions(from:options:)
url: https://developer.apple.com/documentation/coreml/mlcustommodel/predictions(from:options:)
kind: method
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# predictions(from:options:)

*Instance Method*

Predicts output values from the given batch of input features.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
optional func predictions(from inputBatch: any MLBatchProvider, options: MLPredictionOptions) throws -> any MLBatchProvider
```

## Parameters

- `inputBatch`: The batch of feature values the model needs to make its predictions.
- `options`: The options to be applied to the predictions.

## Return Value

A batch provider that represents the model’s predictions for the batch of inputs.

## See Also

### Making predictions

- [`prediction(from:options:)`](prediction(from_options_)~ac495e.md) — Predicts output values from the given input features.
