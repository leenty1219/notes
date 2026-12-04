---
title: "requiresFrameReordering"
path: /documentation/avfoundation/avcompositiontrack/requiresframereordering
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/requiresframereordering
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# requiresFrameReordering

*Instance Property*

A Boolean value that indicates whether samples in the track may have different presentation and decode timestamps.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var requiresFrameReordering: Bool { get }
```

## See Also

### Accessing frame-based characteristics

- [`nominalFrameRate`](nominalframerate.md) — The frame rate of the track, in frames per second.
- [`minFrameDuration`](minframeduration.md) — The minimum duration of the track’s frames.
