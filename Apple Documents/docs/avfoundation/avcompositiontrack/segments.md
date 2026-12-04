---
title: "segments"
path: /documentation/avfoundation/avcompositiontrack/segments
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/segments
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# segments

*Instance Property*

The time mappings from the track’s media samples to its timeline.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var segments: [AVCompositionTrackSegment] { get }
```

## See Also

### Accessing track segments

- [`segment(forTrackTime:)`](segment(fortracktime_)~b5c7f8.md) — Returns a segment whose target time range contains, or is closest to, the specified track time.
