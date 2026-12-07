---
title: "loopEnabled"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/loopenabled
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/loopenabled
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# loopEnabled

*Instance Property*

A Boolean that determines whether the haptic repeats itself on completion.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var loopEnabled: Bool { get set }
```

## See Also

### Setting Playback Properties

- [`loopEnd`](loopend.md) — The time at which to end looping haptic playback.
- [`playbackRate`](playbackrate.md) — The playback rate of the haptic player.
- [`completionHandler`](completionhandler.md) — A completion block that runs after the haptic finishes playing.
- [`CHHapticAdvancedPatternPlayerCompletionHandler`](../chhapticadvancedpatternplayercompletionhandler.md) — A typealias for the completion handler to run after a haptic finishes playback.
