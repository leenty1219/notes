---
title: "anticipatedPlaybackRate"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorpausecommand/anticipatedplaybackrate
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorpausecommand/anticipatedplaybackrate
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# anticipatedPlaybackRate

*Instance Property*

The rate at which the coordinator expects the current item to play.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var anticipatedPlaybackRate: Float { get }
```

## Discussion

Consider this command complete after the player is ready to start playback at the indicated rate.

## See Also

### Accessing command details

- [`shouldBufferInAnticipationOfPlayback`](shouldbufferinanticipationofplayback.md) — A Boolean value that indicates whether the player starts buffering in preparation for a request to begin playback.
