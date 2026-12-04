---
title: "insertEmptyTimeRange(_:)"
path: /documentation/avfoundation/avmutablemovie/insertemptytimerange(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/insertemptytimerange(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# insertEmptyTimeRange(_:)

*Instance Method*

Adds an empty time range to a movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func insertEmptyTimeRange(_ timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to be made empty.

## Discussion

You can’t add empty time ranges to the end of a movie.

## See Also

### Managing time ranges

- [`insertTimeRange(_:of:at:copySampleData:)`](inserttimerange(__of_at_copysampledata_)~4540ce.md) — Inserts all of the tracks in a specified time range of an asset into a movie.
- [`scale(_:toDuration:)`](scale(__toduration_)~1d4dab.md) — Changes the duration of a time range in a movie.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a movie.
