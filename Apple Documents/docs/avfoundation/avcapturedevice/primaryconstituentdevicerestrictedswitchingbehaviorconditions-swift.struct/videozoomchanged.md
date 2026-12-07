---
title: "videoZoomChanged"
path: /documentation/avfoundation/avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# videoZoomChanged

*Type Property*

Restrict switching to a fallback camera only when the device’s video zoom changes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
static var videoZoomChanged: AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions { get }
```

## Discussion

This condition switches cameras when the video zoom factor changes, either by setting a value for the device’s [`videoZoomFactor`](../videozoomfactor.md) property or calling its [`ramp(toVideoZoomFactor:withRate:)`](../ramp(tovideozoomfactor_withrate_)~9af56f.md) method.

> **Note**
>
>  All changes to video zoom factor allow switching to a fallback camera, not only those changes across switch-over zoom factors.

## See Also

### Switching behavior conditions

- [`exposureModeChanged`](exposuremodechanged.md) — Restrict switching to a fallback camera only when the device’s exposure mode changes.
- [`focusModeChanged`](focusmodechanged.md) — Restrict switching to a fallback camera only when the device’s focus mode changes.
