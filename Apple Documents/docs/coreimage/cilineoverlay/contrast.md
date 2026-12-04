---
title: "contrast"
path: /documentation/coreimage/cilineoverlay/contrast
url: https://developer.apple.com/documentation/coreimage/cilineoverlay/contrast
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# contrast

*Instance Property*

The amount of antialiasing to use on the edges produced by this filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var contrast: Float { get set }
```

## Discussion

Higher values produce higher contrast edges, that is, they’re less antialiased.

## See Also

### Instance Properties

- [`nrNoiseLevel`](nrnoiselevel.md) — The noise level of the image, used with camera data, that’s removed before tracing the edges of the image.
- [`nrSharpness`](nrsharpness.md) — The amount of sharpening done when removing noise in the image before tracing the edges of the image.
- [`edgeIntensity`](edgeintensity.md) — The accentuation factor of the Sobel gradient information when tracing the edges of the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`threshold`](threshold.md) — A value that determines edge visibility.
