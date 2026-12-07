---
title: "hours"
path: /documentation/avfoundation/avcapturetimecode/hours
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/hours
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# hours

*Instance Property*

Time component representing the current timecode in hours.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var hours: UInt8
```

## See Also

### Accessing timecode components

- [`frameDuration`](frameduration.md) — Frame duration of the timecode. If unknown, the value is `kCMTimeInvalid`.
- [`frames`](frames.md) — Frame component of the timecode, indicating the frame count within the second.
- [`minutes`](minutes.md) — Time component representing the current timecode in minutes.
- [`seconds`](seconds.md) — Time component representing the current timecode in seconds.
- [`userBits`](userbits.md) — A 32-bit field carrying SMPTE user bits, which are not strictly standardized. User bits are often used for additional metadata such as scene-take information, reel numbers, or dates, but their exact usage is application-dependent.
