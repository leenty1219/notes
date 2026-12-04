---
title: "isLockedVideoFrameDurationSupported"
path: /documentation/avfoundation/avcapturedeviceinput/islockedvideoframedurationsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/islockedvideoframedurationsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isLockedVideoFrameDurationSupported

*Instance Property*

Indicates whether the device input supports locked frame durations.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isLockedVideoFrameDurationSupported: Bool { get }
```

## Discussion

See [`activeLockedVideoFrameDuration`](activelockedvideoframeduration.md) for more information on video frame duration locking.

## See Also

### Locking frame duration

- [`activeLockedVideoFrameDuration`](activelockedvideoframeduration.md) — The receiver’s locked frame duration (the reciprocal of its frame rate). Setting this property guarantees the intra-frame duration delivered by the device input is precisely the frame duration you request.
