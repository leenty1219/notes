---
title: "segments"
path: /documentation/avfoundation/avmutablemovietrack/segments
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/segments
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# segments

*Instance Property*

The time mappings from the track’s media samples to its timeline.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var segments: [AVAssetTrackSegment] { get }
```

## See Also

### Accessing track segments

- [`segment(forTrackTime:)`](segment(fortracktime_)~b5c7f8.md) — Returns a segment whose target time range contains, or is closest to, the specified track time.
