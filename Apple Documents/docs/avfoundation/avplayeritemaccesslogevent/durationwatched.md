---
title: "durationWatched"
path: /documentation/avfoundation/avplayeritemaccesslogevent/durationwatched
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/durationwatched
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# durationWatched

*Instance Property*

The accumulated duration, in seconds, of the media played.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var durationWatched: TimeInterval { get }
```

## Discussion

The property corresponds to “c-duration-watched”.

The value of this property is negative if unknown.

This property is not compatible with key-value observing.

## See Also

### Getting playback-related log events

- [`playbackStartDate`](playbackstartdate.md) — The date and time at which playback began for this event.
- [`playbackSessionID`](playbacksessionid.md) — A GUID that identifies the playback session.
- [`playbackStartOffset`](playbackstartoffset.md) — The offset, in seconds, in the playlist where the last uninterrupted period of playback began.
- [`playbackType`](playbacktype.md) — The playback type.
- [`startupTime`](startuptime.md) — The accumulated duration, in seconds, until the player item is ready to play.
- [`numberOfDroppedVideoFrames`](numberofdroppedvideoframes.md) — The total number of dropped video frames
- [`numberOfStalls`](numberofstalls.md) — The total number of playback stalls encountered.
- [`numberOfSegmentsDownloaded`](numberofsegmentsdownloaded.md) — A count of the media segments downloaded from the server to this client. *(deprecated)*
- [`segmentsDownloadedDuration`](segmentsdownloadedduration.md) — The accumulated duration, in seconds, of the media segments downloaded.
- [`downloadOverdue`](downloadoverdue.md) — The total number of times that downloading the segments took too long.
