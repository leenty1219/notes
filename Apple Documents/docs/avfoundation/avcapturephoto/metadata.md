---
title: "metadata"
path: /documentation/avfoundation/avcapturephoto/metadata
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/metadata
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# metadata

*Instance Property*

A dictionary of metadata describing the captured image.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var metadata: [String : Any] { get }
```

## Discussion

See `CGImageProperties` for possible keys and values. Metadata captured with a photo may include image orientation, Exif camera properties, and Live Photo metadata.

## See Also

### Accessing photo metadata

- [`depthData`](depthdata.md) — Depth or disparity map data captured with the photo.
- [`cameraCalibrationData`](cameracalibrationdata.md) — Calibration information for the camera device that captured the photo.
- [`sourceDeviceType`](sourcedevicetype.md) — The type of device that captured the photo.
- [`portraitEffectsMatte`](portraiteffectsmatte.md) — The portrait effects matte captured with the photo.
