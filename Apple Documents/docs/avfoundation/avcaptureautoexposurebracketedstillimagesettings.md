---
title: "AVCaptureAutoExposureBracketedStillImageSettings"
path: /documentation/avfoundation/avcaptureautoexposurebracketedstillimagesettings
url: https://developer.apple.com/documentation/avfoundation/avcaptureautoexposurebracketedstillimagesettings
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureAutoExposureBracketedStillImageSettings

*Class*

A configuration for defining bracketed photo captures in terms of bias relative to automatic exposure.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureAutoExposureBracketedStillImageSettings
```

## Mentioned in

- [Capturing a bracketed photo sequence](capturing-a-bracketed-photo-sequence.md)

## Overview

An [`AVCaptureAutoExposureBracketedStillImageSettings`](avcaptureautoexposurebracketedstillimagesettings.md) instance defines the exposure target bias setting that should be applied to one image in a bracket. An array of `AVCaptureAutoExposureBracketedStillImageSettings` objects is passed to `captureStillImageBracketAsynchronouslyFromConnection:withSettingsArray:completionHandler:` to specify the bracketing.

The minimum and maximum exposure target bias are properties of the [`AVCaptureDevice`](avcapturedevice.md) instance supplying data to an [`AVCaptureStillImageOutput`](avcapturestillimageoutput.md) instance. If you wish to leave [`exposureTargetBias`](avcaptureautoexposurebracketedstillimagesettings/exposuretargetbias.md) unchanged for this bracketed still image, you may pass the value `AVCaptureExposureTargetBiasCurrent`.

## Topics

### Creating an auto exposure settings instance

- [`autoExposureSettings(exposureTargetBias:)`](avcaptureautoexposurebracketedstillimagesettings/autoexposuresettings(exposuretargetbias_)~3cccc5.md) — Creates an `AVCaptureAutoExposureBracketedStillImageSettings` using the specified exposure target bias.

### Getting the exposure target bias

- [`exposureTargetBias`](avcaptureautoexposurebracketedstillimagesettings/exposuretargetbias.md) — The exposure bias for the auto exposure bracketed settings

## Relationships

### Inherits From

- [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) — The abstract superclass for bracketed photo capture settings.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Bracketed settings types

- [`AVCaptureManualExposureBracketedStillImageSettings`](avcapturemanualexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of specific exposure and ISO values.
- [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) — The abstract superclass for bracketed photo capture settings.
