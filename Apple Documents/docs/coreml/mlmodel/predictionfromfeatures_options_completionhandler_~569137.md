---
title: "predictionFromFeatures:options:completionHandler:"
path: /documentation/coreml/mlmodel/predictionfromfeatures:options:completionhandler:
url: https://developer.apple.com/documentation/coreml/mlmodel/predictionfromfeatures:options:completionhandler:
kind: method
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# predictionFromFeatures:options:completionHandler:

*Instance Method*

Generates a prediction asynchronously from the feature values within the input feature provider using the prediction options.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (void) predictionFromFeatures:(id<MLFeatureProvider>) input options:(MLPredictionOptions *) options completionHandler:(void (^)(id<MLFeatureProvider>output, NSError *error)) completionHandler;
```

## Parameters

- `input`: A feature provider that stores all the input feature values the model needs for a prediction.
- `options`: The runtime settings the model uses as it makes a prediction.
- `completionHandler`: The callback the system invokes when it completes the prediction.

  - **output**: A feature provider that contains the outputs of the prediction.
- **error**: If an error occurs, an error object that describes the error; otherwise, `nil`.

## See Also

### Loading a model

- [`predictionFromFeatures:completionHandler:`](predictionfromfeatures_completionhandler_~4c363b.md) — Generates a prediction asynchronously from the feature values within the input feature provider.
- [`predictionFromFeatures:usingState:options:completionHandler:`](predictionfromfeatures_usingstate_options_completionhandler_~6e0c6d.md) — Run a stateful prediction asynchronously.
