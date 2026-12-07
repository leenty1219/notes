---
title: "cleanAperture"
path: /documentation/avfoundation/avvideoaperturemode/cleanaperture
url: https://developer.apple.com/documentation/avfoundation/avvideoaperturemode/cleanaperture
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# cleanAperture

*Type Property*

The pixel aspect ratio and clean aperture will be applied.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static let cleanAperture: AVVideoApertureMode
```

## Discussion

An image’s clean aperture is a region of video free from transition artifacts caused by the encoding of the signal.

## See Also

### Aperture modes

- [`encodedPixels`](encodedpixels.md) — The encoded dimensions of the image description are displayed.
- [`productionAperture`](productionaperture.md) — The pixel aspect ratio will be applied.
