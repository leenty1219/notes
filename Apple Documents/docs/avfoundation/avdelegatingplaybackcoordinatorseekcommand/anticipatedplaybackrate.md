---
title: "anticipatedPlaybackRate"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand/anticipatedplaybackrate
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand/anticipatedplaybackrate
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# anticipatedPlaybackRate

*Instance Property*

The rate at which the coordinator expects playback to resume.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var anticipatedPlaybackRate: Float { get }
```

## See Also

### Accessing command details

- [`shouldBufferInAnticipationOfPlayback`](shouldbufferinanticipationofplayback.md) — A Boolean value that indicates whether the player starts buffering in anticipation of a request to begin playback.
- [`itemTime`](itemtime.md) — The time to seek to in the item timeline.
- [`completionDueDate`](completionduedate.md) — The deadline by which the coordinator expects the delegate to handle the command.
