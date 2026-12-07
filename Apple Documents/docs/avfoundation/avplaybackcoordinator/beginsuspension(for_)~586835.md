---
title: "beginSuspension(for:)"
path: /documentation/avfoundation/avplaybackcoordinator/beginsuspension(for:)
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/beginsuspension(for:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# beginSuspension(for:)

*Instance Method*

Tells the coordinator to stop sending playback commands temporarily when the playback object disconnects from the group activity.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func beginSuspension(for suspensionReason: AVCoordinatedPlaybackSuspension.Reason) -> AVCoordinatedPlaybackSuspension
```

## Parameters

- `suspensionReason`: The reason for the suspension. Indicate a system-defined value or a custom suspension reason.

## Return Value

A suspension object.

## Discussion

End a suspension by calling its [`end()`](../avcoordinatedplaybacksuspension/end().md) or [`end(proposingNewTime:)`](../avcoordinatedplaybacksuspension/end(proposingnewtime_)~6cc22c.md) method.

## See Also

### Suspending state coordination

- [`AVCoordinatedPlaybackSuspension`](../avcoordinatedplaybacksuspension.md) — An object that represents a temporary suspension of coordinated playback.
- [`expectedItemTime(atHostTime:)`](expecteditemtime(athosttime_)~0730c9.md) — Returns a time in the current item’s timeline that the coordinator expects to play at the specified host time.
