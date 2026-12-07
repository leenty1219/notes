---
title: "insertTimeRanges(_:of:at:)"
path: /documentation/avfoundation/avmutablecompositiontrack/inserttimeranges(_:of:at:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/inserttimeranges(_:of:at:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# insertTimeRanges(_:of:at:)

*Instance Method*

Inserts the time ranges of multiple source tracks into a track of a composition.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func insertTimeRanges(_ timeRanges: [NSValue], of tracks: [AVAssetTrack], at startTime: CMTime) throws
```

## Parameters

- `timeRanges`: The time ranges of media in the source tracks to insert.
- `tracks`: The source asset tracks that contain the media to insert.
- `startTime`: A start time within composition the track to insert the time range.

## See Also

### Managing time ranges

- [`segments`](segments.md) — The track segments that a composition track contains.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds or extends an empty time range within the track.
- [`insertTimeRange(_:of:at:)`](inserttimerange(__of_at_)~73f6ab.md) — Inserts a time range of media from a source track into a composition track.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes a time range of media from a composition track.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range of the track.
