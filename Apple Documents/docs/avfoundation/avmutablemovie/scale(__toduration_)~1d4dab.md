---
title: "scale(_:toDuration:)"
path: /documentation/avfoundation/avmutablemovie/scale(_:toduration:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/scale(_:toduration:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# scale(_:toDuration:)

*Instance Method*

Changes the duration of a time range in a movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func scale(_ timeRange: CMTimeRange, toDuration duration: CMTime)
```

## Parameters

- `timeRange`: The time range to be changed.
- `duration`: The new duration for the time range.

## See Also

### Managing time ranges

- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a movie.
- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts all of the tracks in a specified time range of an asset into a movie.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a movie.
