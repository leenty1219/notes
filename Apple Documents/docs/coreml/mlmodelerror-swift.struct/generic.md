---
title: "generic"
path: /documentation/coreml/mlmodelerror-swift.struct/generic
url: https://developer.apple.com/documentation/coreml/mlmodelerror-swift.struct/generic
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# generic

*Type Property*

An error code for runtime issues that don’t apply to the other error codes.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
static var generic: MLModelError.Code { get }
```

## Discussion

Core ML typically throws this error when it encounters an internal problem.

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
- [`predictionCancelled`](predictioncancelled.md) — An error code for problems related to cancelling the prediction before it completes.
- [`MLModelError.Code`](code.md) — Information about a Core ML model error.
