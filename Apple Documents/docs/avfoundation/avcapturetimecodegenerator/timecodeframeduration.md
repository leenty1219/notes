---
title: "timecodeFrameDuration"
path: /documentation/avfoundation/avcapturetimecodegenerator/timecodeframeduration
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/timecodeframeduration
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# timecodeFrameDuration

*Instance Property*

The frame duration that the generator will use to generate timecodes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var timecodeFrameDuration: CMTime { get set }
```

## See Also

### Configuring the generator

- [`synchronizationTimeout`](synchronizationtimeout.md) — The maximum time interval allowed for source synchronization attempts before timing out.
- [`timecodeAlignmentOffset`](timecodealignmentoffset.md) — The time offset, in seconds, applied to the generated timecode.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Assigns a delegate to receive real-time timecode updates and specifies a queue for callbacks.
