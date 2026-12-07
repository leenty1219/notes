---
title: "isAutoVirtualDeviceFusionEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isautovirtualdevicefusionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isautovirtualdevicefusionenabled
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isAutoVirtualDeviceFusionEnabled

*Instance Property*

A Boolean value that specifies whether to use automatic virtual-device image fusion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isAutoVirtualDeviceFusionEnabled: Bool { get set }
```

## Discussion

When [`isAutoVirtualDeviceFusionEnabled`](isautovirtualdevicefusionenabled.md) and [`isVirtualDeviceFusionSupported`](../avcapturephotooutput/isvirtualdevicefusionsupported.md) are true, the framework may fuse constituent camera images of a virtual device to improve still image quality, depending on the current zoom factor, light levels, and focus position. You can determine whether virtual device fusion is enabled for a particular capture request by inspecting the [`isVirtualDeviceFusionEnabled`](../avcaptureresolvedphotosettings/isvirtualdevicefusionenabled.md) property of [`AVCaptureResolvedPhotoSettings`](../avcaptureresolvedphotosettings.md).

The default value for this property is true, unless you’re capturing a RAW photo or a bracket using [`AVCapturePhotoBracketSettings`](../avcapturephotobracketsettings.md).

> **Note**
>
>  When using the deprecated [`AVCaptureStillImageOutput`](../avcapturestillimageoutput.md) interface with a virtual device, [`isAutoVirtualDeviceFusionEnabled`](isautovirtualdevicefusionenabled.md) is always enabled, if supported.

## See Also

### Configuring photo settings

- [`flashMode`](flashmode.md) — A setting for whether to fire the flash when capturing photos.
- [`isAutoRedEyeReductionEnabled`](isautoredeyereductionenabled.md) — A Boolean value that indicates whether to use auto red-eye reduction on flash captures.
- [`maxPhotoDimensions`](maxphotodimensions.md) — The maximum resolution of the photo to capture.
- [`photoQualityPrioritization`](photoqualityprioritization.md) — A setting that indicates how to prioritize photo quality against speed of photo delivery.
- [`isCameraCalibrationDataDeliveryEnabled`](iscameracalibrationdatadeliveryenabled.md) — A Boolean value that determines whether a dual photo capture also delivers camera calibration data.
- [`isAutoContentAwareDistortionCorrectionEnabled`](isautocontentawaredistortioncorrectionenabled.md) — A Boolean value that specifies whether the photo output, at its discretion, uses content-aware distortion correction on this photo request.
- [`virtualDeviceConstituentPhotoDeliveryEnabledDevices`](virtualdeviceconstituentphotodeliveryenableddevices.md) — The constituent devices for which the virtual device should deliver photos.
- [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) — A Boolean value that determines whether a dual camera device delivers images from both cameras. *(deprecated)*
- [`isAutoDualCameraFusionEnabled`](isautodualcamerafusionenabled.md) — A Boolean value that specifies whether captures automatically combine data from a dual camera device. *(deprecated)*
- [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) — A Boolean value that specifies whether captures use automatic image stabilization. *(deprecated)*
- [`isHighResolutionPhotoEnabled`](ishighresolutionphotoenabled.md) — A Boolean value that specifies whether to capture still images at the highest resolution supported by the active device and format. *(deprecated)*
