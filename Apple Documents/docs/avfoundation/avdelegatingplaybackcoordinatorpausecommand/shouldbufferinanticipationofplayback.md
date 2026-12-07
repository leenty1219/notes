---
title: "shouldBufferInAnticipationOfPlayback"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorpausecommand/shouldbufferinanticipationofplayback
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorpausecommand/shouldbufferinanticipationofplayback
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# shouldBufferInAnticipationOfPlayback

*Instance Property*

A Boolean value that indicates whether the player starts buffering in preparation for a request to begin playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var shouldBufferInAnticipationOfPlayback: Bool { get }
```

## Discussion

A [`true`](../../swift/true.md) value indicates that a participant player requests starting playback at the [`anticipatedPlaybackRate`](anticipatedplaybackrate.md) value.

## See Also

### Accessing command details

- [`anticipatedPlaybackRate`](anticipatedplaybackrate.md) — The rate at which the coordinator expects the current item to play.
