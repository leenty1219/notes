---
title: "insertMediaTimeRange(_:into:)"
path: /documentation/avfoundation/avmutablemovietrack/insertmediatimerange(_:into:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/insertmediatimerange(_:into:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+, watchOS 6.0+"
---

# insertMediaTimeRange(_:into:)

*Instance Method*

Inserts a reference to a media time range into a track.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.12+, visionOS 1.0+, watchOS 6.0+

```swift
func insertMediaTimeRange(_ mediaTimeRange: CMTimeRange, into trackTimeRange: CMTimeRange) -> Bool
```

## Parameters

- `mediaTimeRange`: The presentation time range of the media to be inserted.
- `trackTimeRange`: The time range of the track into which the media is to be inserted.

## Return Value

A Boolean value that indicates whether the insertion was successful.

## Discussion

Use this method after appending samples or sample references to a track’s media. To specify that the media time range be played at its natural rate, pass `mediaTimeRange.duration == trackTimeRange.duration`; otherwise, the ratio between these is used to determine the playback rate. Pass [`invalid`](../../coremedia/cmtime/invalid.md) for `trackTimeRange.start` to indicate that the segment should be appended to the end of the track.

## See Also

### Appending sample data

- [`append(_:)`](append(__)~1fd0af.md) — Appends sample data to a media file and adds sample references for the added data to a track’s media sample tables.
- [`append(_:decodeTime:presentationTime:)`](append(__decodetime_presentationtime_)~b0d569.md) — Appends sample data to a media file and adds sample references for the added data to a track’s media sample tables. *(deprecated)*
