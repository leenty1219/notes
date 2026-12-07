---
title: "currentISO"
path: /documentation/avfoundation/avcapturedevice/currentiso
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/currentiso
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# currentISO

*Type Property*

A constant to indicate not to specify a new ISO value, and instead set it to its current value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class let currentISO: Float
```

## Discussion

A special value that you may pass as the ISO parameter of the [`setExposureModeCustom(duration:iso:completionHandler:)`](setexposuremodecustom(duration_iso_completionhandler_)~8ba315.md) method to indicate that the caller doesn’t specify a value for the ISO property, and to instead set to its current value.

> **Note**
>
>  A device may be adjusting ISO at the time of the call, in which case the value set may differ from the value of thee [`iso`](iso.md) property.

## See Also

### Exposure constants

- [`currentExposureDuration`](currentexposureduration.md) — A special constant representing the current exposure duration setting.
