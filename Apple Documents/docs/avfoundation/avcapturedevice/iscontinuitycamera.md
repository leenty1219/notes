---
title: "isContinuityCamera"
path: /documentation/avfoundation/avcapturedevice/iscontinuitycamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/iscontinuitycamera
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+"
---

# isContinuityCamera

*Instance Property*

A Boolean value that indicates whether the device is a Continuity Camera.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+

```swift
var isContinuityCamera: Bool { get }
```

## Discussion

Continuity Camera enables you to use the rear camera system of iPhone as an external webcam in macOS.

## See Also

### Supporting Continuity Camera

- [`systemPreferredCamera`](systempreferredcamera.md) — A camera the system prefers to use for video and photo capture.
- [`userPreferredCamera`](userpreferredcamera.md) — A camera the user prefers to use for video and photo capture.
- [`companionDeskViewCamera`](companiondeskviewcamera.md) — A Desk View camera associated with a device.
