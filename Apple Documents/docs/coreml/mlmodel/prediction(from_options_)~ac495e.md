---
title: "prediction(from:options:)"
path: /documentation/coreml/mlmodel/prediction(from:options:)
url: https://developer.apple.com/documentation/coreml/mlmodel/prediction(from:options:)
kind: method
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# prediction(from:options:)

*Instance Method*

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func prediction(from input: any MLFeatureProvider, options: MLPredictionOptions) throws -> any MLFeatureProvider
```

## See Also

### Making predictions

- [`prediction(from:)`](prediction(from_)~1c45d3.md)
- [`predictions(fromBatch:)`](predictions(frombatch_)~dcfcc9.md) — Generates predictions for each input feature provider within the batch provider.
- [`predictions(from:options:)`](predictions(from_options_)~f69c6d.md) — Generates a prediction for each input feature provider within the batch provider using the prediction options.
- [`prediction(from:using:)`](prediction(from_using_)~28d85d.md)
- [`prediction(from:using:options:)`](prediction(from_using_options_)~eb1e13.md)
- [`MLPredictionOptions`](../mlpredictionoptions.md) — The options available when making a prediction.
- [`Background Inference`](../../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.inference.md) — An entitlement that lets a background task run inference on the Neural Engine.
