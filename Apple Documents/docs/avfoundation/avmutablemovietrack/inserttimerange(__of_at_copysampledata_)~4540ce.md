---
title: "insertTimeRange(_:of:at:copySampleData:)"
path: /documentation/avfoundation/avmutablemovietrack/inserttimerange(_:of:at:copysampledata:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/inserttimerange(_:of:at:copysampledata:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# insertTimeRange(_:of:at:copySampleData:)

*Instance Method*

Inserts a portion of an asset track into the target movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func insertTimeRange(_ timeRange: CMTimeRange, of track: AVAssetTrack, at startTime: CMTime, copySampleData: Bool) throws
```

## Parameters

- `timeRange`: The time range of the track to insert.
- `track`: An [`AVAssetTrack`](../avassettrack.md) object indicating the source of the inserted media. This value can’t be `nil`.
- `startTime`: The time in the target track at which the media is to be inserted.
- `copySampleData`: A Boolean value that indicates whether sample data is to be copied from the source to the destination during edits. If `YES`, the sample data is written to the location specified by the track property `mediaDataStorage` if non-nil, or else by the movie property `defaultMediaDataStorage` if non-nil; if both are nil, the method fails and returns `NO`. If `NO`, sample data isn’t written and sample references to the samples in their original container are added as necessary.

## See Also

### Managing time ranges

- [`insertEmptyTimeRange(_:)`](insertemptytimerange(__)~337067.md) — Adds an empty time range to a track.
- [`removeTimeRange(_:)`](removetimerange(__)~99e34c.md) — Removes the specified time range from a track.
- [`scaleTimeRange(_:toDuration:)`](scaletimerange(__toduration_)~662e32.md) — Changes the duration of a time range in a track.
