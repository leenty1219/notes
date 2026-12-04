---
title: "externalSyncDevice"
path: /documentation/avfoundation/avcapturedeviceinput/externalsyncdevice
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/externalsyncdevice
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# externalSyncDevice

*Instance Property*

The external sync device currently being followed by this input.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var externalSyncDevice: AVExternalSyncDevice? { get }
```

## Discussion

This readonly property returns the [`AVExternalSyncDevice`](../avexternalsyncdevice.md) instance you provided in [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md). This property returns `nil` when an external sync device is disconnected or fails to calibrate.

## See Also

### Synchronizing with external devices

- [`isExternalSyncSupported`](isexternalsyncsupported.md) — Indicates whether the device input supports being configured to follow an external sync device.
- [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md) — Configures the the device input to follow an external sync device at the given frame duration.
- [`unfollowExternalSyncDevice()`](unfollowexternalsyncdevice().md) — Discontinues external sync.
- [`activeExternalSyncVideoFrameDuration`](activeexternalsyncvideoframeduration.md) — The receiver’s external sync frame duration (the reciprocal of its frame rate) when being driven by an external sync device.
