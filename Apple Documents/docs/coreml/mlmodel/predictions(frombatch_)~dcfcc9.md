---
title: "predictions(fromBatch:)"
path: /documentation/coreml/mlmodel/predictions(frombatch:)
url: https://developer.apple.com/documentation/coreml/mlmodel/predictions(frombatch:)
kind: method
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# predictions(fromBatch:)

*Instance Method*

Generates predictions for each input feature provider within the batch provider.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func predictions(fromBatch inputBatch: any MLBatchProvider) throws -> any MLBatchProvider
```

## Parameters

- `inputBatch`: A batch provider that contains multiple input feature providers. The model makes a prediction for each feature provider.

## Return Value

A batch provider that contains an output feature provider for each prediction.

## Discussion

Use this method to make more than one prediction at one time.

## See Also

### Making predictions

- [`prediction(from:)`](prediction(from_)~1c45d3.md)
- [`prediction(from:options:)`](prediction(from_options_)~ac495e.md)
- [`predictions(from:options:)`](predictions(from_options_)~f69c6d.md) — Generates a prediction for each input feature provider within the batch provider using the prediction options.
- [`prediction(from:using:)`](prediction(from_using_)~28d85d.md)
- [`prediction(from:using:options:)`](prediction(from_using_options_)~eb1e13.md)
- [`MLPredictionOptions`](../mlpredictionoptions.md) — The options available when making a prediction.
- [`Background Inference`](../../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.inference.md) — An entitlement that lets a background task run inference on the Neural Engine.
