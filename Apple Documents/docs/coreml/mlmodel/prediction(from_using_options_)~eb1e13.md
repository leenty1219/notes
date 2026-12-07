---
title: "prediction(from:using:options:)"
path: /documentation/coreml/mlmodel/prediction(from:using:options:)
url: https://developer.apple.com/documentation/coreml/mlmodel/prediction(from:using:options:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# prediction(from:using:options:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func prediction(from inputFeatures: any MLFeatureProvider, using state: MLState, options: MLPredictionOptions) throws -> any MLFeatureProvider
```

## See Also

### Making predictions

- [`prediction(from:)`](prediction(from_)~1c45d3.md)
- [`prediction(from:options:)`](prediction(from_options_)~ac495e.md)
- [`predictions(fromBatch:)`](predictions(frombatch_)~dcfcc9.md) — Generates predictions for each input feature provider within the batch provider.
- [`predictions(from:options:)`](predictions(from_options_)~f69c6d.md) — Generates a prediction for each input feature provider within the batch provider using the prediction options.
- [`prediction(from:using:)`](prediction(from_using_)~28d85d.md)
- [`MLPredictionOptions`](../mlpredictionoptions.md) — The options available when making a prediction.
- [`Background Inference`](../../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.inference.md) — An entitlement that lets a background task run inference on the Neural Engine.
