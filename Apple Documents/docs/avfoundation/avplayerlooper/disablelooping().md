---
title: "disableLooping()"
path: /documentation/avfoundation/avplayerlooper/disablelooping()
url: https://developer.apple.com/documentation/avfoundation/avplayerlooper/disablelooping()
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# disableLooping()

*Instance Method*

Disables looping for the player queue.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
func disableLooping()
```

## Discussion

The player looper will stop performing player queue operations for looping and let the current looping item replica play to the end. The player’s original [`actionAtItemEnd`](../avplayer/actionatitemend-swift.property.md) property will be restored afterwards.

## See Also

### Configuring looping

- [`loopingPlayerItems`](loopingplayeritems.md) — An array containing replicas of the template player item used to accomplish the looping.
