---
title: "completionHandler"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/completionhandler
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/completionhandler
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# completionHandler

*Instance Property*

A completion block that runs after the haptic finishes playing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var completionHandler: CHHapticAdvancedPatternPlayerCompletionHandler { get set }
```

## See Also

### Setting Playback Properties

- [`loopEnabled`](loopenabled.md) — A Boolean that determines whether the haptic repeats itself on completion.
- [`loopEnd`](loopend.md) — The time at which to end looping haptic playback.
- [`playbackRate`](playbackrate.md) — The playback rate of the haptic player.
- [`CHHapticAdvancedPatternPlayerCompletionHandler`](../chhapticadvancedpatternplayercompletionhandler.md) — A typealias for the completion handler to run after a haptic finishes playback.
