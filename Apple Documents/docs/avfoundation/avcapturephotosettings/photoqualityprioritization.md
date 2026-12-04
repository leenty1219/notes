---
title: "photoQualityPrioritization"
path: /documentation/avfoundation/avcapturephotosettings/photoqualityprioritization
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/photoqualityprioritization
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# photoQualityPrioritization

*Instance Property*

A setting that indicates how to prioritize photo quality against speed of photo delivery.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
var photoQualityPrioritization: AVCapturePhotoOutput.QualityPrioritization { get set }
```

## Discussion

[`AVCapturePhotoOutput`](../avcapturephotooutput.md) applies a variety of techniques to improve photo quality, depending on the source device’s [`activeFormat`](../avcapturedevice/activeformat.md). Some of these techniques — which include reducing noise, preserving detail in low light, and freezing motion — can take significant processing time before the system returns a photo to your delegate callback. This property allows you to specify your preferred quality versus speed of delivery.

The default value of this property is [`AVCapturePhotoOutput.QualityPrioritization.balanced`](../avcapturephotooutput/qualityprioritization/balanced.md) and indicates that speed and quality are of equal importance to you.

When you need to prioritize speed at the expense of quality, use [`AVCapturePhotoOutput.QualityPrioritization.speed`](../avcapturephotooutput/qualityprioritization/speed.md). Use [`AVCapturePhotoOutput.QualityPrioritization.quality`](../avcapturephotooutput/qualityprioritization/quality.md) to prioritize the best quality at the expense of speed.

## See Also

### Configuring photo settings

- [`flashMode`](flashmode.md) — A setting for whether to fire the flash when capturing photos.
- [`isAutoRedEyeReductionEnabled`](isautoredeyereductionenabled.md) — A Boolean value that indicates whether to use auto red-eye reduction on flash captures.
- [`maxPhotoDimensions`](maxphotodimensions.md) — The maximum resolution of the photo to capture.
- [`isCameraCalibrationDataDeliveryEnabled`](iscameracalibrationdatadeliveryenabled.md) — A Boolean value that determines whether a dual photo capture also delivers camera calibration data.
- [`isAutoContentAwareDistortionCorrectionEnabled`](isautocontentawaredistortioncorrectionenabled.md) — A Boolean value that specifies whether the photo output, at its discretion, uses content-aware distortion correction on this photo request.
- [`isAutoVirtualDeviceFusionEnabled`](isautovirtualdevicefusionenabled.md) — A Boolean value that specifies whether to use automatic virtual-device image fusion.
- [`virtualDeviceConstituentPhotoDeliveryEnabledDevices`](virtualdeviceconstituentphotodeliveryenableddevices.md) — The constituent devices for which the virtual device should deliver photos.
- [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) — A Boolean value that determines whether a dual camera device delivers images from both cameras. *(deprecated)*
- [`isAutoDualCameraFusionEnabled`](isautodualcamerafusionenabled.md) — A Boolean value that specifies whether captures automatically combine data from a dual camera device. *(deprecated)*
- [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) — A Boolean value that specifies whether captures use automatic image stabilization. *(deprecated)*
- [`isHighResolutionPhotoEnabled`](ishighresolutionphotoenabled.md) — A Boolean value that specifies whether to capture still images at the highest resolution supported by the active device and format. *(deprecated)*
