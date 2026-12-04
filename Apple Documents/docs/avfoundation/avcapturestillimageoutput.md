---
title: "AVCaptureStillImageOutput"
path: /documentation/avfoundation/avcapturestillimageoutput
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput
kind: class
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)"
---

# AVCaptureStillImageOutput

*Class*

A capture output for capturing still photos.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)

```swift
class AVCaptureStillImageOutput
```

## Topics

### Capturing an image

- [`captureStillImageAsynchronously(from:completionHandler:)`](avcapturestillimageoutput/capturestillimageasynchronously(from_completionhandler_)~fc3443.md) — Initiates a still image capture and returns immediately. *(deprecated)*
- [`isCapturingStillImage`](avcapturestillimageoutput/iscapturingstillimage.md) — Indicates whether a still image is being captured. *(deprecated)*

### Getting and setting image stabilization settings

- [`isStillImageStabilizationActive`](avcapturestillimageoutput/isstillimagestabilizationactive.md) — Indicates whether still image stabilization is in use for the current capture. *(deprecated)*
- [`automaticallyEnablesStillImageStabilizationWhenAvailable`](avcapturestillimageoutput/automaticallyenablesstillimagestabilizationwhenavailable.md) — A Boolean value that indicates whether still image stabilization should be automatically enabled. *(deprecated)*
- [`isStillImageStabilizationSupported`](avcapturestillimageoutput/isstillimagestabilizationsupported.md) — A Boolean value that indicates whether the  still image currently being captured supports still image stabilization. *(deprecated)*

### Configuring orientation compensation

- [`isCameraSensorOrientationCompensationSupported`](avcapturestillimageoutput/iscamerasensororientationcompensationsupported.md) *(deprecated)*
- [`isCameraSensorOrientationCompensationEnabled`](avcapturestillimageoutput/iscamerasensororientationcompensationenabled.md) *(deprecated)*

### Configuring image settings

- [`isHighResolutionStillImageOutputEnabled`](avcapturestillimageoutput/ishighresolutionstillimageoutputenabled.md) — A Boolean value that indicates whether the receiver should emit still images at the highest resolution supported by its source `AVCaptureDevice` objects `activeFormat` property. *(deprecated)*
- [`availableImageDataCVPixelFormatTypes`](avcapturestillimageoutput/availableimagedatacvpixelformattypes.md) — The supported image pixel formats that can be specified as output settings. *(deprecated)*
- [`availableImageDataCodecTypes`](avcapturestillimageoutput/availableimagedatacodectypes.md) — The supported image codec formats that can be specified as output settings. *(deprecated)*
- [`outputSettings`](avcapturestillimageoutput/outputsettings.md) — The compression settings for the output. *(deprecated)*
- [Video settings](video-settings.md) — Configure video processing settings using standard key and value constants.

### Image format conversion

- [`jpegStillImageNSDataRepresentation(_:)`](avcapturestillimageoutput/jpegstillimagensdatarepresentation(__)~6ac009.md) — Returns an `NSData` representation of a still image data and metadata attachments in a JPEG sample buffer. *(deprecated)*

### Still image bracketed capture

- [`captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)`](avcapturestillimageoutput/capturestillimagebracketasynchronously(from_withsettingsarray_completionhandler_)~73e680.md) — Captures a still image bracket. *(deprecated)*
- [`maxBracketedCaptureStillImageCount`](avcapturestillimageoutput/maxbracketedcapturestillimagecount.md) — Specifies the maximum number of still images that may be taken in a single bracket. *(deprecated)*
- [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](avcapturestillimageoutput/preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) — Allows the receiver to prepare resources in advance of capturing a still image bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureSupported`](avcapturestillimageoutput/islensstabilizationduringbracketedcapturesupported.md) — A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureEnabled`](avcapturestillimageoutput/islensstabilizationduringbracketedcaptureenabled.md) — A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture. *(deprecated)*

### Creating still image output

- [`init()`](avcapturestillimageoutput/init().md) — Creates new still image output. *(deprecated)*

## Relationships

### Inherits From

- [`AVCaptureOutput`](avcaptureoutput.md) — An abstract superclass for objects that provide media output destinations for a capture session.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Photo capture

- [Capturing consistent color images](capturing-consistent-color-images.md) — Add the power of a photography studio and lighting rig to your app with the new Constant Color API.
- [Capturing still and Live Photos](capturing-still-and-live-photos.md) — Configure and capture single or multiple still images, Live Photos, and other forms of photography.
- [Capturing photos in RAW and Apple ProRAW formats](capturing-photos-in-raw-and-apple-proraw-formats.md) — Support professional photography workflows by enabling minimally processed image capture in your camera app.
- [Supporting Continuity Camera in Your Mac App](../appkit/supporting-continuity-camera-in-your-mac-app.md) — Incorporate scanned documents and pictures from a user’s iPhone, iPad, or iPod touch into your Mac app using Continuity Camera.
- [`AVCapturePhoto`](avcapturephoto.md) — A container for image data from a photo capture output.
- [`AVCaptureDeferredPhotoProxy`](avcapturedeferredphotoproxy.md) — A lightly-processed photo with data that the system may use to process and fetch a higher-resolution asset at a later time.
- [`AVCapturePhotoOutput`](avcapturephotooutput.md) — A capture output for still image, Live Photos, and other photography workflows.
- [`AVCapturePhotoCaptureDelegate`](avcapturephotocapturedelegate.md) — Methods for monitoring progress and receiving results from a photo capture output.
- [`AVCapturePhotoOutputReadinessCoordinator`](avcapturephotooutputreadinesscoordinator.md) — An object that monitors changes to a photo output’s capture readiness.
- [`AVCapturePhotoOutputReadinessCoordinatorDelegate`](avcapturephotooutputreadinesscoordinatordelegate.md) — A delegate protocol to receive updates about a photo output’s capture readiness.
