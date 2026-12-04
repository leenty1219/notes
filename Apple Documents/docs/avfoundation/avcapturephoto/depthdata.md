---
title: "depthData"
path: /documentation/avfoundation/avcapturephoto/depthdata
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/depthdata
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# depthData

*Instance Property*

Depth or disparity map data captured with the photo.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var depthData: AVDepthData? { get }
```

## Mentioned in

- [Capturing photos with depth](../capturing-photos-with-depth.md)

## Discussion

To request capture of depth data alongside a photo (on supported devices), set the [`isDepthDataDeliveryEnabled`](../avcapturephotosettings/isdepthdatadeliveryenabled.md) property of your photo settings object to [`true`](../../swift/true.md) when requesting photo capture. If you did not request depth data delivery, this property’s value is `nil`.

> **Note**
>
>  If you set the [`embedsDepthDataInPhoto`](../avcapturephotosettings/embedsdepthdatainphoto.md) property of your photo object to [`false`](../../swift/false.md) when requesting photo capture, this property still provides depth data, but that data is not included when generating photo file data for output.

## See Also

### Accessing photo metadata

- [`cameraCalibrationData`](cameracalibrationdata.md) — Calibration information for the camera device that captured the photo.
- [`sourceDeviceType`](sourcedevicetype.md) — The type of device that captured the photo.
- [`metadata`](metadata.md) — A dictionary of metadata describing the captured image.
- [`portraitEffectsMatte`](portraiteffectsmatte.md) — The portrait effects matte captured with the photo.
