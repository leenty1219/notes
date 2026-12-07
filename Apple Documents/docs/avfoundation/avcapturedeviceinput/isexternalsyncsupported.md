---
title: "isExternalSyncSupported"
path: /documentation/avfoundation/avcapturedeviceinput/isexternalsyncsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/isexternalsyncsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isExternalSyncSupported

*Instance Property*

Indicates whether the device input supports being configured to follow an external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isExternalSyncSupported: Bool { get }
```

## Discussion

See [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md) for more information on external sync.

## See Also

### Synchronizing with external devices

- [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md) — Configures the the device input to follow an external sync device at the given frame duration.
- [`unfollowExternalSyncDevice()`](unfollowexternalsyncdevice().md) — Discontinues external sync.
- [`activeExternalSyncVideoFrameDuration`](activeexternalsyncvideoframeduration.md) — The receiver’s external sync frame duration (the reciprocal of its frame rate) when being driven by an external sync device.
- [`externalSyncDevice`](externalsyncdevice.md) — The external sync device currently being followed by this input.
