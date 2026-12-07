---
title: "manualExposureSettings(exposureDuration:iso:)"
path: /documentation/avfoundation/avcapturemanualexposurebracketedstillimagesettings/manualexposuresettings(exposureduration:iso:)
url: https://developer.apple.com/documentation/avfoundation/avcapturemanualexposurebracketedstillimagesettings/manualexposuresettings(exposureduration:iso:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# manualExposureSettings(exposureDuration:iso:)

*Type Method*

Creates a configuration of still image settings using the specified exposure duration and ISO.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class func manualExposureSettings(exposureDuration duration: CMTime, iso ISO: Float) -> Self
```

## Parameters

- `duration`: The exposure duration in seconds. Pass `AVCaptureExposureDurationCurrent` to leave the duration unchanged for this bracketed image.
- `ISO`: The film speed in the ISO format. Pass `AVCaptureISOCurrent` to leave the ISO unchanged for this bracketed image.

## Return Value

An initialized `AVCaptureManualExposureBracketedStillImageSettings` instance.
