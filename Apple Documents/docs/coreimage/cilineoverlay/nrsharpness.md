---
title: "nrSharpness"
path: /documentation/coreimage/cilineoverlay/nrsharpness
url: https://developer.apple.com/documentation/coreimage/cilineoverlay/nrsharpness
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# nrSharpness

*Instance Property*

The amount of sharpening done when removing noise in the image before tracing the edges of the image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var nrSharpness: Float { get set }
```

## Discussion

This improves the edge acquisition.

## See Also

### Instance Properties

- [`nrNoiseLevel`](nrnoiselevel.md) — The noise level of the image, used with camera data, that’s removed before tracing the edges of the image.
- [`contrast`](contrast.md) — The amount of antialiasing to use on the edges produced by this filter.
- [`edgeIntensity`](edgeintensity.md) — The accentuation factor of the Sobel gradient information when tracing the edges of the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`threshold`](threshold.md) — A value that determines edge visibility.
