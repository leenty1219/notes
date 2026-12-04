---
title: "CHHapticAdvancedPatternPlayerCompletionHandler"
path: /documentation/corehaptics/chhapticadvancedpatternplayercompletionhandler
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayercompletionhandler
kind: typealias
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticAdvancedPatternPlayerCompletionHandler

*Type Alias*

A typealias for the completion handler to run after a haptic finishes playback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
typealias CHHapticAdvancedPatternPlayerCompletionHandler = ((any Error)?) -> Void
```

## See Also

### Setting Playback Properties

- [`loopEnabled`](chhapticadvancedpatternplayer/loopenabled.md) — A Boolean that determines whether the haptic repeats itself on completion.
- [`loopEnd`](chhapticadvancedpatternplayer/loopend.md) — The time at which to end looping haptic playback.
- [`playbackRate`](chhapticadvancedpatternplayer/playbackrate.md) — The playback rate of the haptic player.
- [`completionHandler`](chhapticadvancedpatternplayer/completionhandler.md) — A completion block that runs after the haptic finishes playing.
