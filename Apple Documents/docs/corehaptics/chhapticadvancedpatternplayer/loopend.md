---
title: "loopEnd"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/loopend
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/loopend
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# loopEnd

*Instance Property*

The time at which to end looping haptic playback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var loopEnd: TimeInterval { get set }
```

## See Also

### Setting Playback Properties

- [`loopEnabled`](loopenabled.md) — A Boolean that determines whether the haptic repeats itself on completion.
- [`playbackRate`](playbackrate.md) — The playback rate of the haptic player.
- [`completionHandler`](completionhandler.md) — A completion block that runs after the haptic finishes playing.
- [`CHHapticAdvancedPatternPlayerCompletionHandler`](../chhapticadvancedpatternplayercompletionhandler.md) — A typealias for the completion handler to run after a haptic finishes playback.
