---
title: "AVCapturePhotoBracketSettings"
path: /documentation/avfoundation/avcapturephotobracketsettings
url: https://developer.apple.com/documentation/avfoundation/avcapturephotobracketsettings
kind: class
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCapturePhotoBracketSettings

*Class*

A specification of the features and settings to use for a photo capture request that captures multiple images with varied settings.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCapturePhotoBracketSettings
```

## Mentioned in

- [Capturing a bracketed photo sequence](capturing-a-bracketed-photo-sequence.md)

## Overview

To take a bracketed capture, you create and configure an [`AVCapturePhotoBracketSettings`](avcapturephotobracketsettings.md) object, using [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) objects to describe the individual captures in the bracket, and then pass it to the [`AVCapturePhotoOutput`](avcapturephotooutput.md) [`capturePhoto(with:delegate:)`](avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method.

To request a bracketed capture, follow these steps:

1. Create an array of [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) objects describing the number of images to capture in the bracket and the variations on capture settings between them.
2. Create a bracketed photo settings object with the [`init(rawPixelFormatType:processedFormat:bracketedSettings:)`](avcapturephotobracketsettings/init(rawpixelformattype_processedformat_bracketedsettings_)~97aa42.md) initializer, passing the array of bracketed still image settings, along with the processed format (such as JPEG) or RAW format to capture images in.
3. Configure other settings to share across all images in the bracket, such as the [`isLensStabilizationEnabled`](avcapturephotobracketsettings/islensstabilizationenabled.md) property and certain inherited properties.

> **Important**
>
>  Bracketed capture supports only the [`isHighResolutionPhotoEnabled`](avcapturephotosettings/ishighresolutionphotoenabled.md) and [`previewPhotoFormat`](avcapturephotosettings/previewphotoformat.md) settings defined by the [`AVCapturePhotoSettings`](avcapturephotosettings.md) superclass. Bracketed capture does not support flash, auto stabilization, or Live Photos—attempting to set any of the corresponding properties raises an exception.

1. Initiate capture by passing the bracketed photo settings object to your photo output’s [`capturePhoto(with:delegate:)`](avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method, along with a delegate object to receive messages about the progress and results of the capture.

> **Tip**
>
>  Capturing a multiple-image bracket may require allocation of additional resources. See the [`setPreparedPhotoSettingsArray(_:completionHandler:)`](avcapturephotooutput/setpreparedphotosettingsarray(__completionhandler_)~40d390.md) method.

1. The photo output calls your delegate’s [`photoOutput(_:didFinishProcessingPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](avcapturephotocapturedelegate/photooutput(__didfinishprocessingphoto_previewphoto_resolvedsettings_bracketsettings_error_)~7570a5.md) or [`photoOutput(_:didFinishProcessingRawPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](avcapturephotocapturedelegate/photooutput(__didfinishprocessingrawphoto_previewphoto_resolvedsettings_bracketsettings_error_)~b2b2ae.md) methods many times corresponding to the number of captures in the bracket. Each call provides the [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) object indicating which capture in the bracket the captured image corresponds to.

The following code example illustrates capturing a bracket of three RAW images with varying exposure value settings.

Listing 1. Capturing a Multi-Exposure Bracket

**Swift**

```swift
func captureRAWAutoExposureBracket() {
    guard myCapturePhotoOutput.maxBracketedCapturePhotoCount >= 3 else { return }
    
    // Specify a 3-shot bracket, where exposure compensation varies between each shot.
    let makeSettings = AVCaptureAutoExposureBracketedStillImageSettings.autoExposureSettingsWithExposureTargetBias
    let bracketedStillImageSettings = [-2, 0, 2].map { makeSettings(Float($0))! }
    let rawFormat = myCapturePhotoOutput.availableRawPhotoCVPixelFormatTypes.first!.unsignedIntValue as OSType
    
    let settings = AVCapturePhotoBracketSettings(format: nil, rawPixelFormatType: rawFormat, bracketedSettings: bracketedStillImageSettings)
    settings.lensStabilizationEnabled = myCapturePhotoOutput.lensStabilizationDuringBracketedCaptureSupported
    
    myCapturePhotoOutput.capturePhotoWithSettings(settings, delegate: self)
    // Three RAW photos will be delivered.
}
```

**Objective-C**

```objc
- (void)captureRAWAutoExposureBracket {
    if ( myCapturePhotoOutput.maxBracketedCapturePhotoCount < 3 ) { return; }
 
    // Specify a 3-shot bracket, where exposure compensation varies between each shot.
    NSArray *bracketedStillImageSettings = @[ [AVCaptureAutoExposureBracketedStillImageSettings autoExposureSettingsWithExposureTargetBias:-2.],
                              [AVCaptureAutoExposureBracketedStillImageSettings autoExposureSettingsWithExposureTargetBias:0.],
                              [AVCaptureAutoExposureBracketedStillImageSettings autoExposureSettingsWithExposureTargetBias:2.] ];
     OSType rawFormat = [[myCapturePhotoOutput.availableRawPhotoCVPixelFormatTypes firstObject] intValue];
 
    AVCapturePhotoBracketSettings *settings = [[AVCapturePhotoBracketSettings alloc] initWithFormat:nil rawPixelFormatType:rawFormat bracketedSettings:bracketedStillImageSettings];
    settings.lensStabilizationEnabled = myCapturePhotoOutput.isLensStabilizationDuringBracketedCaptureSupported;
 
    [myCapturePhotoOutput capturePhotoWithSettings:settings delegate:self];
    // Three RAW photos will be delivered to the delegate.
}
```

## Topics

### Creating a bracket settings object

- [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:bracketedSettings:)`](avcapturephotobracketsettings/init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_bracketedsettings_)~844c0e.md) — Creates a photo settings object for capture in both RAW format and a processed format.
- [`init(rawPixelFormatType:processedFormat:bracketedSettings:)`](avcapturephotobracketsettings/init(rawpixelformattype_processedformat_bracketedsettings_)~97aa42.md) — Creates a photo settings object for the specified bracket of captures, in the specified formats.

### Working with bracketed settings

- [`bracketedSettings`](avcapturephotobracketsettings/bracketedsettings.md) — An array describing the number of and settings for images to produce in a bracketed capture.
- [`isLensStabilizationEnabled`](avcapturephotobracketsettings/islensstabilizationenabled.md) — A Boolean value that specifies whether to stabilize the lens for the duration of the bracketed capture.

### Bracketed settings types

- [`AVCaptureAutoExposureBracketedStillImageSettings`](avcaptureautoexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of bias relative to automatic exposure.
- [`AVCaptureManualExposureBracketedStillImageSettings`](avcapturemanualexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of specific exposure and ISO values.
- [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) — The abstract superclass for bracketed photo capture settings.

## Relationships

### Inherits From

- [`AVCapturePhotoSettings`](avcapturephotosettings.md) — A specification of the features and settings to use for a single photo capture request.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Photo settings

- [`AVCapturePhotoSettings`](avcapturephotosettings.md) — A specification of the features and settings to use for a single photo capture request.
- [`AVCaptureResolvedPhotoSettings`](avcaptureresolvedphotosettings.md) — A description of the features and settings in use for an in-progress or complete photo capture request.
