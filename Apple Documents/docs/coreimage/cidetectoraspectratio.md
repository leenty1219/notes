---
title: "CIDetectorAspectRatio"
path: /documentation/coreimage/cidetectoraspectratio
url: https://developer.apple.com/documentation/coreimage/cidetectoraspectratio
kind: var
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# CIDetectorAspectRatio

*Global Variable*

An option specifying the aspect ratio (width divided by height) of rectangles to search for.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
let CIDetectorAspectRatio: String
```

## Discussion

The value of this key is an [`NSNumber`](../foundation/nsnumber.md) object whose value is a positive floating-point number. Use this option with the [`CIDetectorTypeRectangle`](cidetectortyperectangle.md) detector type to fine-tune the accuracy of the detector. For example, to more accurately find a business card (3.5 x 2 inches) in an image, specify an aspect ratio of `1.75` (3.5 / 2).

## See Also

### Constants

- [`CIDetectorImageOrientation`](cidetectorimageorientation.md) — An option for the display orientation of the image whose features you want to detect.
- [`CIDetectorEyeBlink`](cidetectoreyeblink.md) — An option for whether Core Image will perform additional processing to recognize closed eyes in detected faces.
- [`CIDetectorSmile`](cidetectorsmile.md) — An option for whether Core Image will perform additional processing to recognize smiles in detected faces.
- [`CIDetectorFocalLength`](cidetectorfocallength.md) — An option identifying the focal length in pixels used in capturing images to be processed by the detector.
- [`CIDetectorReturnSubFeatures`](cidetectorreturnsubfeatures.md) — An option specifying whether to return feature information for components of detected features.
