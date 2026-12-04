---
title: "playbackRate"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/playbackrate
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/playbackrate
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# playbackRate

*Instance Property*

The playback rate of the haptic player.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var playbackRate: Float { get set }
```

## See Also

### Setting Playback Properties

- [`loopEnabled`](loopenabled.md) — A Boolean that determines whether the haptic repeats itself on completion.
- [`loopEnd`](loopend.md) — The time at which to end looping haptic playback.
- [`completionHandler`](completionhandler.md) — A completion block that runs after the haptic finishes playing.
- [`CHHapticAdvancedPatternPlayerCompletionHandler`](../chhapticadvancedpatternplayercompletionhandler.md) — A typealias for the completion handler to run after a haptic finishes playback.
