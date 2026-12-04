---
title: "isFlashEnabled"
path: /documentation/avfoundation/avcaptureresolvedphotosettings/isflashenabled
url: https://developer.apple.com/documentation/avfoundation/avcaptureresolvedphotosettings/isflashenabled
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isFlashEnabled

*Instance Property*

A Boolean value indicating whether the camera flash fires for this capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isFlashEnabled: Bool { get }
```

## Discussion

This property corresponds to the [`AVCapturePhotoSettings`](../avcapturephotosettings.md) property [`flashMode`](../avcapturephotosettings/flashmode.md).

If you specify a flash mode of [`AVCaptureDevice.FlashMode.auto`](../avcapturedevice/flashmode-swift.enum/auto.md) when requesting a capture, the device automatically chooses whether to use the flash based on the scene contents at the moment of capture. Therefore, you don’t know whether the flash will fire until right before the moment of capture. When the photo output calls your [`photoOutput(_:willBeginCaptureFor:)`](../avcapturephotocapturedelegate/photooutput(__willbegincapturefor_)~e14024.md) method (or other delegate methods that occur later in the capture process), you can use this property to determine whether a capture uses the flash.

> **Note**
>
>  The flash can also become temporarily disabled if the device is too hot. In this case, the flash will not fire even if you specify a flash mode of [`AVCaptureDevice.FlashMode.on`](../avcapturedevice/flashmode-swift.enum/on.md), and the resolved photo settings object passed to your [`AVCapturePhotoCaptureDelegate`](../avcapturephotocapturedelegate.md) method has a [`isFlashEnabled`](isflashenabled.md) value of [`false`](../../swift/false.md). To detect when the flash is temporarily disabled, key-value observe the [`isFlashAvailable`](../avcapturedevice/isflashavailable.md) property.

## See Also

### Examining photo capture settings

- [`isRedEyeReductionEnabled`](isredeyereductionenabled.md) — A Boolean value indicating whether the camera automatically reduces red-eye when capturing photos.
- [`isVirtualDeviceFusionEnabled`](isvirtualdevicefusionenabled.md) — A Boolean value that specifies whether the system automatically uses virtual device image fusion.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the system uses fast capture prioritization when capturing the photo.
- [`isContentAwareDistortionCorrectionEnabled`](iscontentawaredistortioncorrectionenabled.md) — A Boolean value that indicates whether the system applies content-aware distortion correction when capturing the photo.
- [`isStillImageStabilizationEnabled`](isstillimagestabilizationenabled.md) — A Boolean value indicating whether this capture uses image stabilization. *(deprecated)*
- [`isDualCameraFusionEnabled`](isdualcamerafusionenabled.md) — A Boolean value indicating whether this capture combines image data from a dual camera. *(deprecated)*
