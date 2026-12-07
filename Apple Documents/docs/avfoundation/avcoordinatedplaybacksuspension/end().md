---
title: "end()"
path: /documentation/avfoundation/avcoordinatedplaybacksuspension/end()
url: https://developer.apple.com/documentation/avfoundation/avcoordinatedplaybacksuspension/end()
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# end()

*Instance Method*

Ends a suspension.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func end()
```

## Discussion

If this is the last suspension, the coordinator adjusts the timing of its playback object to match the group.

To end a suspension and simultaneously propose a new playback time to the group, call the [`end(proposingNewTime:)`](end(proposingnewtime_)~6cc22c.md) method.

## See Also

### Ending a suspension

- [`end(proposingNewTime:)`](end(proposingnewtime_)~6cc22c.md) — Ends a suspension and proposes a new playback time to the group.
