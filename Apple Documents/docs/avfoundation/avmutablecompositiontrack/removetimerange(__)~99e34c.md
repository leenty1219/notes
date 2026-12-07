---
title: "removeTimeRange(_:)"
path: /documentation/avfoundation/avmutablecompositiontrack/removetimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/removetimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# removeTimeRange(_:)

*Instance Method*

Removes a time range of media from a composition track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func removeTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to remove.

## See Also

### Managing time ranges

- [`segments`](segments.md) — The track segments that a composition track contains.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within the track.
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts a time range of media from a source track into a composition track.
- [`insertTimeRanges(_:of:at:)`](inserttimeranges(__of_at_)~5871f8.md) — Inserts the time ranges of multiple source tracks into a track of a composition.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range of the track.
