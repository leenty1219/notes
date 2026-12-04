---
title: "unfollowExternalSyncDevice()"
path: /documentation/avfoundation/avcapturedeviceinput/unfollowexternalsyncdevice()
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/unfollowexternalsyncdevice()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# unfollowExternalSyncDevice()

*Instance Method*

Discontinues external sync.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func unfollowExternalSyncDevice()
```

## Discussion

This method stops your input from syncing to the external sync device you specified in [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md).

## See Also

### Synchronizing with external devices

- [`isExternalSyncSupported`](isexternalsyncsupported.md) — Indicates whether the device input supports being configured to follow an external sync device.
- [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md) — Configures the the device input to follow an external sync device at the given frame duration.
- [`activeExternalSyncVideoFrameDuration`](activeexternalsyncvideoframeduration.md) — The receiver’s external sync frame duration (the reciprocal of its frame rate) when being driven by an external sync device.
- [`externalSyncDevice`](externalsyncdevice.md) — The external sync device currently being followed by this input.
