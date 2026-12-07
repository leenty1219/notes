---
title: "removeTimeRange(_:)"
path: /documentation/avfoundation/avmutablemovietrack/removetimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/removetimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# removeTimeRange(_:)

*Instance Method*

Removes the specified time range from a track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func removeTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to remove.

## See Also

### Managing time ranges

- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts a portion of an asset track into the target movie.
- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a track.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range in a track.
