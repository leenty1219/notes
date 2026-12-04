---
title: "isAutoContentAwareDistortionCorrectionEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isautocontentawaredistortioncorrectionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isautocontentawaredistortioncorrectionenabled
kind: property
module: AVFoundation
platforms: "iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, tvOS 17.0+"
---

# isAutoContentAwareDistortionCorrectionEnabled

*Instance Property*

A Boolean value that specifies whether the photo output, at its discretion, uses content-aware distortion correction on this photo request.

**Availability:** iOS 14.1+, iPadOS 14.1+, Mac Catalyst 14.1+, tvOS 17.0+

```swift
var isAutoContentAwareDistortionCorrectionEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Enabling this setting introduces a small amount of latency when processing the photo request.

## See Also

### Configuring photo settings

- [`flashMode`](flashmode.md) — A setting for whether to fire the flash when capturing photos.
- [`isAutoRedEyeReductionEnabled`](isautoredeyereductionenabled.md) — A Boolean value that indicates whether to use auto red-eye reduction on flash captures.
- [`maxPhotoDimensions`](maxphotodimensions.md) — The maximum resolution of the photo to capture.
- [`photoQualityPrioritization`](photoqualityprioritization.md) — A setting that indicates how to prioritize photo quality against speed of photo delivery.
- [`isCameraCalibrationDataDeliveryEnabled`](iscameracalibrationdatadeliveryenabled.md) — A Boolean value that determines whether a dual photo capture also delivers camera calibration data.
- [`isAutoVirtualDeviceFusionEnabled`](isautovirtualdevicefusionenabled.md) — A Boolean value that specifies whether to use automatic virtual-device image fusion.
- [`virtualDeviceConstituentPhotoDeliveryEnabledDevices`](virtualdeviceconstituentphotodeliveryenableddevices.md) — The constituent devices for which the virtual device should deliver photos.
- [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) — A Boolean value that determines whether a dual camera device delivers images from both cameras. *(deprecated)*
- [`isAutoDualCameraFusionEnabled`](isautodualcamerafusionenabled.md) — A Boolean value that specifies whether captures automatically combine data from a dual camera device. *(deprecated)*
- [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) — A Boolean value that specifies whether captures use automatic image stabilization. *(deprecated)*
- [`isHighResolutionPhotoEnabled`](ishighresolutionphotoenabled.md) — A Boolean value that specifies whether to capture still images at the highest resolution supported by the active device and format. *(deprecated)*
