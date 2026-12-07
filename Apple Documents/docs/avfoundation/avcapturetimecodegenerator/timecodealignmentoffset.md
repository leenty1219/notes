---
title: "timecodeAlignmentOffset"
path: /documentation/avfoundation/avcapturetimecodegenerator/timecodealignmentoffset
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/timecodealignmentoffset
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# timecodeAlignmentOffset

*Instance Property*

The time offset, in seconds, applied to the generated timecode.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var timecodeAlignmentOffset: TimeInterval { get set }
```

## Discussion

This offset allows fine-tuning of time alignment for synchronization with external sources or to accommodate any intentional delay. The default value is 0 seconds.

## See Also

### Configuring the generator

- [`synchronizationTimeout`](synchronizationtimeout.md) — The maximum time interval allowed for source synchronization attempts before timing out.
- [`timecodeFrameDuration`](timecodeframeduration.md) — The frame duration that the generator will use to generate timecodes.
- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Assigns a delegate to receive real-time timecode updates and specifies a queue for callbacks.
