---
title: "minSupportedExternalSyncFrameDuration"
path: /documentation/avfoundation/avcapturedevice/minsupportedexternalsyncframeduration
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/minsupportedexternalsyncframeduration
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# minSupportedExternalSyncFrameDuration

*Instance Property*

The minimum frame duration that can be passed as the `videoFrameDuration` when directing your device input to follow an external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var minSupportedExternalSyncFrameDuration: CMTime { get }
```

## Discussion

Use this property as the minimum allowable frame duration to pass to `AVCaptureDeviceInput/follow:externalSyncDevice:videoFrameDuration:delegate:` when you want to follow an external sync device. This property returns `kCMTimeInvalid` when the device’s’ current configuration does not support external sync device following.

## See Also

### Synchronizing with external devices

- [`isFollowingExternalSyncDevice`](isfollowingexternalsyncdevice.md) — Whether the device is following an external sync device.
- [`isVideoFrameDurationLocked`](isvideoframedurationlocked.md) — Whether the device’s video frame rate (expressed as a duration) is currently locked.
- [`minSupportedLockedVideoFrameDuration`](minsupportedlockedvideoframeduration.md) — The maximum frame rate (expressed as a minimum duration) that can be set on an input associated with this device.
