---
title: "downloadOverdue"
path: /documentation/avfoundation/avplayeritemaccesslogevent/downloadoverdue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/downloadoverdue
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# downloadOverdue

*Instance Property*

The total number of times that downloading the segments took too long.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var downloadOverdue: Int { get }
```

## Discussion

The value of the property is negative if unknown.

This property corresponds to “c-overdue”.

This property is not compatible with key-value observing.

## See Also

### Getting playback-related log events

- [`playbackStartDate`](playbackstartdate.md) — The date and time at which playback began for this event.
- [`playbackSessionID`](playbacksessionid.md) — A GUID that identifies the playback session.
- [`playbackStartOffset`](playbackstartoffset.md) — The offset, in seconds, in the playlist where the last uninterrupted period of playback began.
- [`playbackType`](playbacktype.md) — The playback type.
- [`startupTime`](startuptime.md) — The accumulated duration, in seconds, until the player item is ready to play.
- [`durationWatched`](durationwatched.md) — The accumulated duration, in seconds, of the media played.
- [`numberOfDroppedVideoFrames`](numberofdroppedvideoframes.md) — The total number of dropped video frames
- [`numberOfStalls`](numberofstalls.md) — The total number of playback stalls encountered.
- [`numberOfSegmentsDownloaded`](numberofsegmentsdownloaded.md) — A count of the media segments downloaded from the server to this client. *(deprecated)*
- [`segmentsDownloadedDuration`](segmentsdownloadedduration.md) — The accumulated duration, in seconds, of the media segments downloaded.
