---
title: "inputImage"
path: /documentation/coreimage/cilineoverlay/inputimage
url: https://developer.apple.com/documentation/coreimage/cilineoverlay/inputimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# inputImage

*Instance Property*

The image to use as an input image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var inputImage: CIImage? { get set }
```

## See Also

### Instance Properties

- [`nrNoiseLevel`](nrnoiselevel.md) — The noise level of the image, used with camera data, that’s removed before tracing the edges of the image.
- [`nrSharpness`](nrsharpness.md) — The amount of sharpening done when removing noise in the image before tracing the edges of the image.
- [`contrast`](contrast.md) — The amount of antialiasing to use on the edges produced by this filter.
- [`edgeIntensity`](edgeintensity.md) — The accentuation factor of the Sobel gradient information when tracing the edges of the image.
- [`threshold`](threshold.md) — A value that determines edge visibility.
