---
title: "insertEmptyTimeRange(_:)"
path: /documentation/avfoundation/avmutablecompositiontrack/insertemptytimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/insertemptytimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# insertEmptyTimeRange(_:)

*Instance Method*

Adds or extends an empty time range within the track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func insertEmptyTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The empty time range to insert.

## See Also

### Managing time ranges

- [`segments`](segments.md) — The track segments that a composition track contains.
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts a time range of media from a source track into a composition track.
- [`insertTimeRanges(_:of:at:)`](inserttimeranges(__of_at_)~5871f8.md) — Inserts the time ranges of multiple source tracks into a track of a composition.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a time range of media from a composition track.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range of the track.
