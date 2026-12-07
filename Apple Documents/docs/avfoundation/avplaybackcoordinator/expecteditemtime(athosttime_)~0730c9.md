---
title: "expectedItemTime(atHostTime:)"
path: /documentation/avfoundation/avplaybackcoordinator/expecteditemtime(athosttime:)
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/expecteditemtime(athosttime:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# expectedItemTime(atHostTime:)

*Instance Method*

Returns a time in the current item’s timeline that the coordinator expects to play at the specified host time.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func expectedItemTime(atHostTime hostClockTime: CMTime) -> CMTime
```

## Parameters

- `hostClockTime`: The host time to return a player item time for.

## Return Value

A time in the current item’s timeline.

## See Also

### Suspending state coordination

- [`beginSuspension(for:)`](beginsuspension(for_)~586835.md) — Tells the coordinator to stop sending playback commands temporarily when the playback object disconnects from the group activity.
- [`AVCoordinatedPlaybackSuspension`](../avcoordinatedplaybacksuspension.md) — An object that represents a temporary suspension of coordinated playback.
