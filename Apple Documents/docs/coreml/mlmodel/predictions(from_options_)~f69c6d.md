---
title: "predictions(from:options:)"
path: /documentation/coreml/mlmodel/predictions(from:options:)
url: https://developer.apple.com/documentation/coreml/mlmodel/predictions(from:options:)
kind: method
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# predictions(from:options:)

*Instance Method*

Generates a prediction for each input feature provider within the batch provider using the prediction options.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func predictions(from inputBatch: any MLBatchProvider, options: MLPredictionOptions) throws -> any MLBatchProvider
```

## Parameters

- `inputBatch`: A batch provider that contains multiple input feature providers. The model makes a prediction for each feature provider.
- `options`: The runtime settings the model uses as it makes a prediction.

## Return Value

A batch provider that contains an output feature provider for each prediction.

## Discussion

Use this method to make more than one prediction at one time.

## See Also

### Making predictions

- [`prediction(from:)`](prediction(from_)~1c45d3.md)
- [`prediction(from:options:)`](prediction(from_options_)~ac495e.md)
- [`predictions(fromBatch:)`](predictions(frombatch_)~dcfcc9.md) — Generates predictions for each input feature provider within the batch provider.
- [`prediction(from:using:)`](prediction(from_using_)~28d85d.md)
- [`prediction(from:using:options:)`](prediction(from_using_options_)~eb1e13.md)
- [`MLPredictionOptions`](../mlpredictionoptions.md) — The options available when making a prediction.
- [`Background Inference`](../../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.inference.md) — An entitlement that lets a background task run inference on the Neural Engine.
