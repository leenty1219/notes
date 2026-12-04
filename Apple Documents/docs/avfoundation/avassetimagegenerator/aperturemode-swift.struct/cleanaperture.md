---
title: "cleanAperture"
path: /documentation/avfoundation/avassetimagegenerator/aperturemode-swift.struct/cleanaperture
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/aperturemode-swift.struct/cleanaperture
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# cleanAperture

*Type Property*

A mode that applies both pixel aspect ratio and clean aperture.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
static let cleanAperture: AVAssetImageGenerator.ApertureMode
```

## Discussion

An image’s clean aperture is a region of video free from transition artifacts caused by the encoding of the signal.

## See Also

### Aperture modes

- [`encodedPixels`](encodedpixels.md) — A mode that applies neither pixel aspect ratio nor clean aperture.
- [`productionAperture`](productionaperture.md) — A mode that applies only pixel aspect ratio.
