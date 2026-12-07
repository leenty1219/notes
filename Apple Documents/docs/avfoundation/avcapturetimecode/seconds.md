---
title: "seconds"
path: /documentation/avfoundation/avcapturetimecode/seconds
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/seconds
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# seconds

*Instance Property*

Time component representing the current timecode in seconds.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var seconds: UInt8
```

## See Also

### Accessing timecode components

- [`frameDuration`](frameduration.md) — Frame duration of the timecode. If unknown, the value is `kCMTimeInvalid`.
- [`frames`](frames.md) — Frame component of the timecode, indicating the frame count within the second.
- [`hours`](hours.md) — Time component representing the current timecode in hours.
- [`minutes`](minutes.md) — Time component representing the current timecode in minutes.
- [`userBits`](userbits.md) — A 32-bit field carrying SMPTE user bits, which are not strictly standardized. User bits are often used for additional metadata such as scene-take information, reel numbers, or dates, but their exact usage is application-dependent.
