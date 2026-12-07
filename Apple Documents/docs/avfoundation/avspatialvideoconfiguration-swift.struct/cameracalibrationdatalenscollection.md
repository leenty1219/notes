---
title: "cameraCalibrationDataLensCollection"
path: /documentation/avfoundation/avspatialvideoconfiguration-swift.struct/cameracalibrationdatalenscollection
url: https://developer.apple.com/documentation/avfoundation/avspatialvideoconfiguration-swift.struct/cameracalibrationdatalenscollection
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# cameraCalibrationDataLensCollection

*Instance Property*

Specifies intrinsic and extrinsic parameters for single or multiple lenses.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var cameraCalibrationDataLensCollection: CMFormatDescription.Extensions.Value.CameraCalibrationDataLensCollection?
```

## Discussion

The property value is an array of dictionaries describing the camera calibration data for each lens. The camera calibration data includes intrinsics and extrinics with other parameters.  This property is only applicable when the projection kind is kCMTagProjectionTypeParametricImmersive.  Can be nil if the value is unknown.

## See Also

### Modifying the configuration

- [`cameraSystemBaseline`](camerasystembaseline.md) — Specifies the distance between centers of the lenses of the camera system that created the video.
- [`disparityAdjustment`](disparityadjustment.md) — Specifies a relative shift of the left and right images, which changes the zero parallax plane.
- [`horizontalFieldOfView`](horizontalfieldofview.md) — Specifies horizontal field of view in thousandths of a degree. Can be nil if the value is unknown.
