---
title: "playerTime(forNodeTime:)"
path: /documentation/avfaudio/avaudioplayernode/playertime(fornodetime:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/playertime(fornodetime:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# playerTime(forNodeTime:)

*Instance Method*

Converts from node time to player time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func playerTime(forNodeTime nodeTime: AVAudioTime) -> AVAudioTime?
```

## Parameters

- `nodeTime`: The node time.

## Return Value

A time relative to the player’s start time, or `nil` if the player isn’t playing.

## Discussion

For more information about this method and its inverse [`nodeTime(forPlayerTime:)`](nodetime(forplayertime_)~546785.md), see [Player timeline](../avaudioplayernode.md#Player-timeline).

## See Also

### Converting node and player times

- [`nodeTime(forPlayerTime:)`](nodetime(forplayertime_)~546785.md) — Converts from player time to node time.
