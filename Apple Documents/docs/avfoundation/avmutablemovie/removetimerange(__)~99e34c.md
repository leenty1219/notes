---
title: "removeTimeRange(_:)"
path: /documentation/avfoundation/avmutablemovie/removetimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/removetimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# removeTimeRange(_:)

*Instance Method*

Removes the specified time range from a movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func removeTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to be removed.

## See Also

### Managing time ranges

- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a movie.
- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts all of the tracks in a specified time range of an asset into a movie.
- [`scale(_:toDuration:)`](scale(__toduration_)~1d4dab.md) — Changes the duration of a time range in a movie.
