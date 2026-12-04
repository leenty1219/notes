---
title: "threshold"
path: /documentation/coreimage/cilineoverlay/threshold
url: https://developer.apple.com/documentation/coreimage/cilineoverlay/threshold
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# threshold

*Instance Property*

A value that determines edge visibility.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var threshold: Float { get set }
```

## Discussion

Larger values thin out the edges.

## See Also

### Instance Properties

- [`nrNoiseLevel`](nrnoiselevel.md) — The noise level of the image, used with camera data, that’s removed before tracing the edges of the image.
- [`nrSharpness`](nrsharpness.md) — The amount of sharpening done when removing noise in the image before tracing the edges of the image.
- [`contrast`](contrast.md) — The amount of antialiasing to use on the edges produced by this filter.
- [`edgeIntensity`](edgeintensity.md) — The accentuation factor of the Sobel gradient information when tracing the edges of the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
