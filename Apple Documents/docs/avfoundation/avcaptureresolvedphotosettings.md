---
title: "AVCaptureResolvedPhotoSettings"
path: /documentation/avfoundation/avcaptureresolvedphotosettings
url: https://developer.apple.com/documentation/avfoundation/avcaptureresolvedphotosettings
kind: class
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVCaptureResolvedPhotoSettings

*Class*

A description of the features and settings in use for an in-progress or complete photo capture request.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
class AVCaptureResolvedPhotoSettings
```

## Mentioned in

- [Configuring camera capture to collect a Portrait Effects matte](configuring-camera-capture-to-collect-a-portrait-effects-matte.md)
- [Tracking photo capture progress](tracking-photo-capture-progress.md)

## Overview

When you request a photo capture using the [`AVCapturePhotoOutput`](avcapturephotooutput.md) [`capturePhoto(with:delegate:)`](avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method, you describe the settings for that capture request in an [`AVCapturePhotoSettings`](avcapturephotosettings.md) object. When the capture begins, the photo output calls your delegate methods and provides an [`AVCaptureResolvedPhotoSettings`](avcaptureresolvedphotosettings.md) object detailing the settings that are in effect for that capture. Resolved photo settings objects are immutable; they describe a request that has already been made.

The [`uniqueID`](avcaptureresolvedphotosettings/uniqueid.md) property of a resolved photo settings object passed to one of your [`AVCapturePhotoCaptureDelegate`](avcapturephotocapturedelegate.md) methods matches the [`uniqueID`](avcapturephotosettings/uniqueid.md) value of the [`AVCapturePhotoSettings`](avcapturephotosettings.md) object you passed when requesting capture. Use this value to determine which delegate method calls correspond to which capture requests.

Some photo capture settings are automatic, such as the [`flashMode`](avcapturephotosettings/flashmode.md) property. For such settings, the photo output determines whether to use that feature at the moment of capture—you don’t know when requesting a capture whether the feature is active when the capture completes. When the photo output calls your delegate methods, the provided [`AVCaptureResolvedPhotoSettings`](avcaptureresolvedphotosettings.md) object details which automatic features have been set for that capture.

Likewise, the dimensions of an output image or movie may not be set until the moment of capture. For example, when you specify a thumbnail size with the [`previewPhotoFormat`](avcapturephotosettings/previewphotoformat.md) setting, the photo output chooses dimensions that best match your requested size while preserving the aspect ratio of the captured photo. When the photo output calls your delegate methods, use the [`previewDimensions`](avcaptureresolvedphotosettings/previewdimensions.md) property of the resolved settings to find the actual preview image dimensions. See the methods listed in Examining Output Dimensions for other cases where output dimensions can change at capture time.

## Topics

### Resolving photo capture requests

- [`uniqueID`](avcaptureresolvedphotosettings/uniqueid.md) — The unique identifier for the photo capture this settings object corresponds to.
- [`expectedPhotoCount`](avcaptureresolvedphotosettings/expectedphotocount.md) — The number of photo capture results in the capture request.

### Examining photo capture settings

- [`isFlashEnabled`](avcaptureresolvedphotosettings/isflashenabled.md) — A Boolean value indicating whether the camera flash fires for this capture.
- [`isRedEyeReductionEnabled`](avcaptureresolvedphotosettings/isredeyereductionenabled.md) — A Boolean value indicating whether the camera automatically reduces red-eye when capturing photos.
- [`isVirtualDeviceFusionEnabled`](avcaptureresolvedphotosettings/isvirtualdevicefusionenabled.md) — A Boolean value that specifies whether the system automatically uses virtual device image fusion.
- [`isFastCapturePrioritizationEnabled`](avcaptureresolvedphotosettings/isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the system uses fast capture prioritization when capturing the photo.
- [`isContentAwareDistortionCorrectionEnabled`](avcaptureresolvedphotosettings/iscontentawaredistortioncorrectionenabled.md) — A Boolean value that indicates whether the system applies content-aware distortion correction when capturing the photo.
- [`isStillImageStabilizationEnabled`](avcaptureresolvedphotosettings/isstillimagestabilizationenabled.md) — A Boolean value indicating whether this capture uses image stabilization. *(deprecated)*
- [`isDualCameraFusionEnabled`](avcaptureresolvedphotosettings/isdualcamerafusionenabled.md) — A Boolean value indicating whether this capture combines image data from a dual camera. *(deprecated)*

### Examining output dimensions

- [`photoDimensions`](avcaptureresolvedphotosettings/photodimensions.md) — The size, in pixels, of the photo image (in a processed format, such as JPEG) that the capture delivers.
- [`deferredPhotoProxyDimensions`](avcaptureresolvedphotosettings/deferredphotoproxydimensions.md) — The resolved dimensions of the photo proxy when using deferred photo delivery.
- [`rawPhotoDimensions`](avcaptureresolvedphotosettings/rawphotodimensions.md) — The size, in pixels, of the RAW-format photo image that the capture delivers.
- [`previewDimensions`](avcaptureresolvedphotosettings/previewdimensions.md) — The size, in pixels, of the preview image that the system delivers with the capture.
- [`embeddedThumbnailDimensions`](avcaptureresolvedphotosettings/embeddedthumbnaildimensions.md) — The size, in pixels, of the thumbnail image that the capture delivers.
- [`rawEmbeddedThumbnailDimensions`](avcaptureresolvedphotosettings/rawembeddedthumbnaildimensions.md) — The size, in pixels, of the RAW-format embedded thumbnail image that the capture delivers.
- [`livePhotoMovieDimensions`](avcaptureresolvedphotosettings/livephotomoviedimensions.md) — The size, in pixels, of the Live Photo movie content that the capture delivers.
- [`portraitEffectsMatteDimensions`](avcaptureresolvedphotosettings/portraiteffectsmattedimensions.md) — The size, in pixels, of the portrait effects matte that the capture delivers.
- [`dimensionsForSemanticSegmentationMatte(ofType:)`](avcaptureresolvedphotosettings/dimensionsforsemanticsegmentationmatte(oftype_)~3335e7.md) — Retrieves the resolved dimensions of the semantic segmentation mattes that the photo output delivers.
- [`photoProcessingTimeRange`](avcaptureresolvedphotosettings/photoprocessingtimerange.md) — The time range in which to expect the system to deliver the photo to the delegate.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Photo settings

- [`AVCapturePhotoSettings`](avcapturephotosettings.md) — A specification of the features and settings to use for a single photo capture request.
- [`AVCapturePhotoBracketSettings`](avcapturephotobracketsettings.md) — A specification of the features and settings to use for a photo capture request that captures multiple images with varied settings.
