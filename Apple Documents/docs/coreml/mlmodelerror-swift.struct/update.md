---
title: "update"
path: /documentation/coreml/mlmodelerror-swift.struct/update
url: https://developer.apple.com/documentation/coreml/mlmodelerror-swift.struct/update
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# update

*Type Property*

An error code for problems related to on-device model updates.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var update: MLModelError.Code { get }
```

## Discussion

Core ML typically throws this error when the update process encounters a problem at runtime, such as an [`MLMultiArray`](../mlmultiarray.md) input with an incorrect shape.

## See Also

### Error Codes

- [`featureType`](featuretype.md) — An error code for problems related to model features.
- [`parameters`](parameters.md) — An error code for problems related to model parameters.
- [`modelCollection`](modelcollection.md) — An error code for problems related to retrieving a model collection from the deployment system.
- [`modelDecryptionKeyFetch`](modeldecryptionkeyfetch.md) — An error code for problems related to retrieving a model’s decryption key.
- [`modelDecryption`](modeldecryption.md) — An error code for problems related to decrypting models.
- [`customLayer`](customlayer.md) — An error code for problems related to custom layers.
- [`customModel`](custommodel.md) — An error code for problems related to custom models.
- [`io`](io.md) — An error code for problems related to the system’s input or output.
- [`predictionCancelled`](predictioncancelled.md) — An error code for problems related to cancelling the prediction before it completes.
- [`generic`](generic.md) — An error code for runtime issues that don’t apply to the other error codes.
- [`MLModelError.Code`](code.md) — Information about a Core ML model error.
