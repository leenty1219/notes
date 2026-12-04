---
title: "model"
path: /documentation/coreimage/cicoremlmodel/model
url: https://developer.apple.com/documentation/coreimage/cicoremlmodel/model
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# model

*Instance Property*

The Core ML model used to apply the effect on the image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var model: MLModel { get set }
```

## See Also

### Instance Properties

- [`headIndex`](headindex.md) — A number that specifies which output of a multihead Core ML model applies the effect on the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`softmaxNormalization`](softmaxnormalization.md) — A Boolean value that specifies whether to apply Softmax normalization to the output of the model.
