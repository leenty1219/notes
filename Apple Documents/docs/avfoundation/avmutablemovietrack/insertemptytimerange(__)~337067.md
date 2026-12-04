---
title: "insertEmptyTimeRange(_:)"
path: /documentation/avfoundation/avmutablemovietrack/insertemptytimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/insertemptytimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# insertEmptyTimeRange(_:)

*Instance Method*

Adds an empty time range to a track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func insertEmptyTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: A time range to insert.

## Discussion

You can’t add empty time ranges to the end of a track.

## See Also

### Managing time ranges

- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts a portion of an asset track into the target movie.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a track.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range in a track.
