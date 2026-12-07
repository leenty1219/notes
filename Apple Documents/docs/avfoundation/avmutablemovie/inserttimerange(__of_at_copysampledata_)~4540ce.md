---
title: "insertTimeRange(_:of:at:copySampleData:)"
path: /documentation/avfoundation/avmutablemovie/inserttimerange(_:of:at:copysampledata:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/inserttimerange(_:of:at:copysampledata:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# insertTimeRange(_:of:at:copySampleData:)

*Instance Method*

Inserts all of the tracks in a specified time range of an asset into a movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func insertTimeRange(_ timeRange: CMTimeRange, of asset: AVAsset, at startTime: CMTime, copySampleData: Bool) throws
```

## Parameters

- `timeRange`: The time range of the asset to be inserted.
- `asset`: An [`AVAsset`](../avasset.md) object indicating the source of the inserted media. This value can’t be `nil`.
- `startTime`: The time in the target movie at which the media is to be inserted.
- `copySampleData`: A Boolean value that indicates whether sample data is to be copied from the source to the destination during edits.

## Discussion

This method may add new tracks to the target movie to ensure that all tracks of the asset are represented in the inserted time range.

## See Also

### Managing time ranges

- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a movie.
- [`scale(_:toDuration:)`](scale(__toduration_)~1d4dab.md) — Changes the duration of a time range in a movie.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a movie.
