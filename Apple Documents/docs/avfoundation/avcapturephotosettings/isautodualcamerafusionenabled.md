---
title: "isAutoDualCameraFusionEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isautodualcamerafusionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isautodualcamerafusionenabled
kind: property
module: AVFoundation
platforms: "iOS 10.2+ (deprecated 13.0), iPadOS 10.2+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isAutoDualCameraFusionEnabled

*Instance Property*

A Boolean value that specifies whether captures automatically combine data from a dual camera device.

**Availability:** iOS 10.2+ (deprecated 13.0), iPadOS 10.2+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isAutoDualCameraFusionEnabled: Bool { get set }
```

## Discussion

The default setting is [`true`](../../swift/true.md), unless you are capturing a RAW photo. (By definition, RAW photos are unprocessed, and image fusion involves processing the captured image).

When you enable this setting, a dual-camera device automatically combines samples from both cameras to produce a higher quality image. This property applies only when using the [`builtInDualCamera`](../avcapturedevice/devicetype-swift.struct/builtindualcamera.md) device type on supported devices.

> **Tip**
>
>  Image processing, including dual camera fusion, increases capture time. To capture photos at the highest possible speed (like in the built-in Camera app’s burst mode), set the [`isAutoDualCameraFusionEnabled`](isautodualcamerafusionenabled.md) and [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) properties to [`false`](../../swift/false.md) and the [`flashMode`](flashmode.md) property to [`AVCaptureDevice.FlashMode.off`](../avcapturedevice/flashmode-swift.enum/off.md).

## See Also

### Configuring photo settings

- [`flashMode`](flashmode.md) — A setting for whether to fire the flash when capturing photos.
- [`isAutoRedEyeReductionEnabled`](isautoredeyereductionenabled.md) — A Boolean value that indicates whether to use auto red-eye reduction on flash captures.
- [`maxPhotoDimensions`](maxphotodimensions.md) — The maximum resolution of the photo to capture.
- [`photoQualityPrioritization`](photoqualityprioritization.md) — A setting that indicates how to prioritize photo quality against speed of photo delivery.
- [`isCameraCalibrationDataDeliveryEnabled`](iscameracalibrationdatadeliveryenabled.md) — A Boolean value that determines whether a dual photo capture also delivers camera calibration data.
- [`isAutoContentAwareDistortionCorrectionEnabled`](isautocontentawaredistortioncorrectionenabled.md) — A Boolean value that specifies whether the photo output, at its discretion, uses content-aware distortion correction on this photo request.
- [`isAutoVirtualDeviceFusionEnabled`](isautovirtualdevicefusionenabled.md) — A Boolean value that specifies whether to use automatic virtual-device image fusion.
- [`virtualDeviceConstituentPhotoDeliveryEnabledDevices`](virtualdeviceconstituentphotodeliveryenableddevices.md) — The constituent devices for which the virtual device should deliver photos.
- [`isDualCameraDualPhotoDeliveryEnabled`](isdualcameradualphotodeliveryenabled.md) — A Boolean value that determines whether a dual camera device delivers images from both cameras. *(deprecated)*
- [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) — A Boolean value that specifies whether captures use automatic image stabilization. *(deprecated)*
- [`isHighResolutionPhotoEnabled`](ishighresolutionphotoenabled.md) — A Boolean value that specifies whether to capture still images at the highest resolution supported by the active device and format. *(deprecated)*
