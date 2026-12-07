---
title: "headIndex"
path: /documentation/coreimage/cicoremlmodel/headindex
url: https://developer.apple.com/documentation/coreimage/cicoremlmodel/headindex
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# headIndex

*Instance Property*

A number that specifies which output of a multihead Core ML model applies the effect on the image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var headIndex: Float { get set }
```

## See Also

### Instance Properties

- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`model`](model.md) — The Core ML model used to apply the effect on the image.
- [`softmaxNormalization`](softmaxnormalization.md) — A Boolean value that specifies whether to apply Softmax normalization to the output of the model.
