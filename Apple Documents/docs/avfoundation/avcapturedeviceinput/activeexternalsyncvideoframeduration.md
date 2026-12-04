---
title: "activeExternalSyncVideoFrameDuration"
path: /documentation/avfoundation/avcapturedeviceinput/activeexternalsyncvideoframeduration
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/activeexternalsyncvideoframeduration
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# activeExternalSyncVideoFrameDuration

*Instance Property*

The receiver’s external sync frame duration (the reciprocal of its frame rate) when being driven by an external sync device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var activeExternalSyncVideoFrameDuration: CMTime { get }
```

## Discussion

Set up your input to follow an external sync device by calling [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md).

> **Note**
>
> The value of this readonly property is `kCMTimeInvalid` unless the [`AVExternalSyncDevice`](../avexternalsyncdevice.md) is actively driving the [`AVCaptureDeviceInput`](../avcapturedeviceinput.md). This is reflected by the [`status`](../avexternalsyncdevice/status.md) being either `AVExternalSyncDeviceStatusActiveSync` or `AVExternalSyncDeviceStatusFreeRunSync`.

## See Also

### Synchronizing with external devices

- [`isExternalSyncSupported`](isexternalsyncsupported.md) — Indicates whether the device input supports being configured to follow an external sync device.
- [`follow(_:videoFrameDuration:delegate:)`](follow(__videoframeduration_delegate_)~71d0cd.md) — Configures the the device input to follow an external sync device at the given frame duration.
- [`unfollowExternalSyncDevice()`](unfollowexternalsyncdevice().md) — Discontinues external sync.
- [`externalSyncDevice`](externalsyncdevice.md) — The external sync device currently being followed by this input.
