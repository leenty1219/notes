---
title: "realTimeClockSource"
path: /documentation/avfoundation/avcapturetimecodegenerator/realtimeclocksource
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/realtimeclocksource
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# realTimeClockSource

*Type Property*

A predefined timecode source synchronized to the real-time system clock.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
class var realTimeClockSource: AVCaptureTimecode.Source { get }
```

## Discussion

This class property provides a default timecode source based on the real-time system clock, requiring no external device. It is ideal for live events or scenarios where alignment with the current time of day is necessary.

## See Also

### Managing sources

- [`currentSource`](currentsource.md) — The active timecode source used by [`AVCaptureTimecodeGenerator`](../avcapturetimecodegenerator.md) to maintain clock synchronization for accurate timecode generation.
- [`availableSources`](availablesources.md) — An array of available timecode synchronization sources that can be used by the timecode generator.
- [`frameCountSource`](framecountsource.md) — A frame counter timecode source that operates independently of any internal or external synchronization.
- [`startSynchronization(source:)`](startsynchronization(source_)~6225f7.md) — Synchronizes the generator with the specified timecode source.
