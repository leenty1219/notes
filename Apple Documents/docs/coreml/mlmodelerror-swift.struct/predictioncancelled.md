---
title: "predictionCancelled"
path: /documentation/coreml/mlmodelerror-swift.struct/predictioncancelled
url: https://developer.apple.com/documentation/coreml/mlmodelerror-swift.struct/predictioncancelled
kind: property
module: Core ML
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# predictionCancelled

*Type Property*

An error code for problems related to cancelling the prediction before it completes.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static var predictionCancelled: MLModelError.Code { get }
```

## See Also

### Error Codes

- [`featureType`](featuretype.md) — An error code for problems related to model features.
- [`parameters`](parameters.md) — An error code for problems related to model parameters.
- [`modelCollection`](modelcollection.md) — An error code for problems related to retrieving a model collection from the deployment system.
- [`modelDecryptionKeyFetch`](modeldecryptionkeyfetch.md) — An error code for problems related to retrieving a model’s decryption key.
- [`modelDecryption`](modeldecryption.md) — An error code for problems related to decrypting models.
- [`update`](update.md) — An error code for problems related to on-device model updates.
- [`customLayer`](customlayer.md) — An error code for problems related to custom layers.
- [`customModel`](custommodel.md) — An error code for problems related to custom models.
- [`io`](io.md) — An error code for problems related to the system’s input or output.
- [`generic`](generic.md) — An error code for runtime issues that don’t apply to the other error codes.
- [`MLModelError.Code`](code.md) — Information about a Core ML model error.
