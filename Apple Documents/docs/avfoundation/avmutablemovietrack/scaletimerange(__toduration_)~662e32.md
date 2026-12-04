---
title: "scaleTimeRange(_:toDuration:)"
path: /documentation/avfoundation/avmutablemovietrack/scaletimerange(_:toduration:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/scaletimerange(_:toduration:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# scaleTimeRange(_:toDuration:)

*Instance Method*

Changes the duration of a time range in a track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func scaleTimeRange(_ timeRange: CMTimeRange, toDuration duration: CMTime)
```

## Parameters

- `timeRange`: The time range to change.
- `duration`: The new duration for the time range.

## See Also

### Managing time ranges

- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts a portion of an asset track into the target movie.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a track.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a track.
