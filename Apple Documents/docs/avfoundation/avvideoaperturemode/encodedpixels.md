---
title: "encodedPixels"
path: /documentation/avfoundation/avvideoaperturemode/encodedpixels
url: https://developer.apple.com/documentation/avfoundation/avvideoaperturemode/encodedpixels
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# encodedPixels

*Type Property*

The encoded dimensions of the image description are displayed.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static let encodedPixels: AVVideoApertureMode
```

## Discussion

The image is not cropped to the clean aperture region and is not scaled according to the pixel aspect ratio.

## See Also

### Aperture modes

- [`cleanAperture`](cleanaperture.md) — The pixel aspect ratio and clean aperture will be applied.
- [`productionAperture`](productionaperture.md) — The pixel aspect ratio will be applied.
