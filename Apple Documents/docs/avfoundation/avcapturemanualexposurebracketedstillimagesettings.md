---
title: "AVCaptureManualExposureBracketedStillImageSettings"
path: /documentation/avfoundation/avcapturemanualexposurebracketedstillimagesettings
url: https://developer.apple.com/documentation/avfoundation/avcapturemanualexposurebracketedstillimagesettings
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureManualExposureBracketedStillImageSettings

*Class*

A configuration for defining bracketed photo captures in terms of specific exposure and ISO values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureManualExposureBracketedStillImageSettings
```

## Mentioned in

- [Capturing a bracketed photo sequence](capturing-a-bracketed-photo-sequence.md)

## Overview

The `AVCaptureManualExposureBracketedStillImageSettings` class is a concrete subclass of the `AVCaptureBracketedStillImageSettings` class used when bracketing exposure duration and ISO.

An `AVCaptureManualExposureBracketedStillImageSettings` instance defines exposure duration and ISO settings that should be applied to one image in a bracket. An array of `AVCaptureManualExposureBracketedStillImageSettings` objects is passed to `captureStillImageBracketAsynchronouslyFromConnection:withSettingsArray:completionHandler:` to specify the bracketing.

You can query the minimum and maximum duration and ISO properties of the [`AVCaptureDevice`](avcapturedevice.md) instance supplying data to an [`AVCaptureStillImageOutput`](avcapturestillimageoutput.md) instance. If you wish to leave [`exposureDuration`](avcapturemanualexposurebracketedstillimagesettings/exposureduration.md) unchanged for this bracketed still image, you pass the value `AVCaptureExposureDurationCurrent` when creating the instance. To keep the ISO unchanged, you pass `AVCaptureISOCurrent` when creating the instance.

## Topics

### Creating a manual bracketed exposure settings instance

- [`manualExposureSettings(exposureDuration:iso:)`](avcapturemanualexposurebracketedstillimagesettings/manualexposuresettings(exposureduration_iso_)~5cd251.md) — Creates a configuration of still image settings using the specified exposure duration and ISO.

### Getting manual exposure setting values

- [`iso`](avcapturemanualexposurebracketedstillimagesettings/iso.md) — The ISO for the still image.
- [`exposureDuration`](avcapturemanualexposurebracketedstillimagesettings/exposureduration.md) — The exposure duration for the still image.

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

- [`AVCaptureAutoExposureBracketedStillImageSettings`](avcaptureautoexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of bias relative to automatic exposure.
- [`AVCaptureBracketedStillImageSettings`](avcapturebracketedstillimagesettings.md) — The abstract superclass for bracketed photo capture settings.
