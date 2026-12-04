---
title: "nodeTime(forPlayerTime:)"
path: /documentation/avfaudio/avaudioplayernode/nodetime(forplayertime:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/nodetime(forplayertime:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nodeTime(forPlayerTime:)

*Instance Method*

Converts from player time to node time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func nodeTime(forPlayerTime playerTime: AVAudioTime) -> AVAudioTime?
```

## Parameters

- `playerTime`: A time relative to the player’s start time.

## Return Value

A node time, or `nil` if the player isn’t playing.

## Discussion

For more information about this method and its inverse [`playerTime(forNodeTime:)`](playertime(fornodetime_)~077db9.md), see [Player timeline](../avaudioplayernode.md#Player-timeline).

## See Also

### Converting node and player times

- [`playerTime(forNodeTime:)`](playertime(fornodetime_)~077db9.md) — Converts from node time to player time.
