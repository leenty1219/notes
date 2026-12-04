---
title: "currentExposureDuration"
path: /documentation/avfoundation/avcapturedevice/currentexposureduration
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/currentexposureduration
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# currentExposureDuration

*Type Property*

A special constant representing the current exposure duration setting.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class let currentExposureDuration: CMTime
```

## Discussion

Pass this value to [`setExposureModeCustom(duration:iso:completionHandler:)`](setexposuremodecustom(duration_iso_completionhandler_)~8ba315.md) to lock exposure duration to its current value (that’s, to disable autoexposure).

## See Also

### Exposure constants

- [`currentISO`](currentiso.md) — A constant to indicate not to specify a new ISO value, and instead set it to its current value.
