---
title: "MLModelError"
path: /documentation/coreml/mlmodelerror-swift.struct
url: https://developer.apple.com/documentation/coreml/mlmodelerror-swift.struct
kind: struct
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLModelError

*Structure*

Information about a Core ML model error.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct MLModelError
```

## Topics

### Error Codes

- [`featureType`](mlmodelerror-swift.struct/featuretype.md) — An error code for problems related to model features.
- [`parameters`](mlmodelerror-swift.struct/parameters.md) — An error code for problems related to model parameters.
- [`modelCollection`](mlmodelerror-swift.struct/modelcollection.md) — An error code for problems related to retrieving a model collection from the deployment system.
- [`modelDecryptionKeyFetch`](mlmodelerror-swift.struct/modeldecryptionkeyfetch.md) — An error code for problems related to retrieving a model’s decryption key.
- [`modelDecryption`](mlmodelerror-swift.struct/modeldecryption.md) — An error code for problems related to decrypting models.
- [`update`](mlmodelerror-swift.struct/update.md) — An error code for problems related to on-device model updates.
- [`customLayer`](mlmodelerror-swift.struct/customlayer.md) — An error code for problems related to custom layers.
- [`customModel`](mlmodelerror-swift.struct/custommodel.md) — An error code for problems related to custom models.
- [`io`](mlmodelerror-swift.struct/io.md) — An error code for problems related to the system’s input or output.
- [`predictionCancelled`](mlmodelerror-swift.struct/predictioncancelled.md) — An error code for problems related to cancelling the prediction before it completes.
- [`generic`](mlmodelerror-swift.struct/generic.md) — An error code for runtime issues that don’t apply to the other error codes.
- [`MLModelError.Code`](mlmodelerror-swift.struct/code.md) — Information about a Core ML model error.

### Error Domain

- [`MLModelErrorDomain`](mlmodelerrordomain.md) — The domain for Core ML errors.
- [`errorDomain`](mlmodelerror-swift.struct/errordomain.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Model errors

- [`MLModelError.Code`](mlmodelerror-swift.struct/code.md) — Information about a Core ML model error.
- [`MLModelErrorDomain`](mlmodelerrordomain.md) — The domain for Core ML errors.
