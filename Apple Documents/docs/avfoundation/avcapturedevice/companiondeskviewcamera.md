---
title: "companionDeskViewCamera"
path: /documentation/avfoundation/avcapturedevice/companiondeskviewcamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/companiondeskviewcamera
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+"
---

# companionDeskViewCamera

*Instance Property*

A Desk View camera associated with a device.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+

```swift
var companionDeskViewCamera: AVCaptureDevice? { get }
```

## Discussion

The value provides an Desk View camera for a device, if one exists, that derives its framing from the device’s ultra wide camera. When multiple Continuity Camera devices are available on the system, use this property to a relate a particular instance with its associated Desk View device.

## See Also

### Supporting Continuity Camera

- [`systemPreferredCamera`](systempreferredcamera.md) — A camera the system prefers to use for video and photo capture.
- [`userPreferredCamera`](userpreferredcamera.md) — A camera the user prefers to use for video and photo capture.
- [`isContinuityCamera`](iscontinuitycamera.md) — A Boolean value that indicates whether the device is a Continuity Camera.
