---
title: "shouldBufferInAnticipationOfPlayback"
path: /documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand/shouldbufferinanticipationofplayback
url: https://developer.apple.com/documentation/avfoundation/avdelegatingplaybackcoordinatorseekcommand/shouldbufferinanticipationofplayback
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# shouldBufferInAnticipationOfPlayback

*Instance Property*

A Boolean value that indicates whether the player starts buffering in anticipation of a request to begin playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var shouldBufferInAnticipationOfPlayback: Bool { get }
```

## See Also

### Accessing command details

- [`anticipatedPlaybackRate`](anticipatedplaybackrate.md) — The rate at which the coordinator expects playback to resume.
- [`itemTime`](itemtime.md) — The time to seek to in the item timeline.
- [`completionDueDate`](completionduedate.md) — The deadline by which the coordinator expects the delegate to handle the command.
