---
title: "isStillImageStabilizationEnabled"
path: /documentation/avfoundation/avcaptureresolvedphotosettings/isstillimagestabilizationenabled
url: https://developer.apple.com/documentation/avfoundation/avcaptureresolvedphotosettings/isstillimagestabilizationenabled
kind: property
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 10.0+ (deprecated 13.0)"
---

# isStillImageStabilizationEnabled

*Instance Property*

A Boolean value indicating whether this capture uses image stabilization.

**Availability:** iOS 10.0+ (deprecated 13.0), iPadOS 10.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), tvOS 10.0+ (deprecated 13.0)

```swift
var isStillImageStabilizationEnabled: Bool { get }
```

## Discussion

This property corresponds to the [`AVCapturePhotoSettings`](../avcapturephotosettings.md) property [`isAutoStillImageStabilizationEnabled`](../avcapturephotosettings/isautostillimagestabilizationenabled.md).

When this value is [`true`](../../swift/true.md), the device automatically applies stabilization in low-light conditions to counteract hand shake. Automatic stabilization always includes digital image stabilization, and may also include optical lens stabilization, based on the current device.

If you specify automatic stabilization when requesting a capture, the device automatically chooses whether to use image stabilization based on the scene contents at the moment of capture. Therefore, you don’t know whether the system uses stabilization until right before the moment of capture. When the photo output calls your [`photoOutput(_:willBeginCaptureFor:)`](../avcapturephotocapturedelegate/photooutput(__willbegincapturefor_)~e14024.md) method (or other delegate methods that occur later in the capture process), you can use this property to determine whether stabilization is active.

## See Also

### Examining photo capture settings

- [`isFlashEnabled`](isflashenabled.md) — A Boolean value indicating whether the camera flash fires for this capture.
- [`isRedEyeReductionEnabled`](isredeyereductionenabled.md) — A Boolean value indicating whether the camera automatically reduces red-eye when capturing photos.
- [`isVirtualDeviceFusionEnabled`](isvirtualdevicefusionenabled.md) — A Boolean value that specifies whether the system automatically uses virtual device image fusion.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the system uses fast capture prioritization when capturing the photo.
- [`isContentAwareDistortionCorrectionEnabled`](iscontentawaredistortioncorrectionenabled.md) — A Boolean value that indicates whether the system applies content-aware distortion correction when capturing the photo.
- [`isDualCameraFusionEnabled`](isdualcamerafusionenabled.md) — A Boolean value indicating whether this capture combines image data from a dual camera. *(deprecated)*
