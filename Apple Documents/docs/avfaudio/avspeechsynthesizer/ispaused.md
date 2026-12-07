---
title: "isPaused"
path: /documentation/avfaudio/avspeechsynthesizer/ispaused
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/ispaused
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isPaused

*Instance Property*

A Boolean value that indicates whether a speech synthesizer is in a paused state.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isPaused: Bool { get }
```

## Discussion

If `true`, the speech synthesizer is in a paused state after beginning to speak an utterance; otherwise, `false`.

## See Also

### Inspecting a speech synthesizer

- [`isSpeaking`](isspeaking.md) — A Boolean value that indicates whether the speech synthesizer is speaking or is in a paused state and has utterances to speak.
