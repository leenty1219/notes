---
title: "isSpeaking"
path: /documentation/avfaudio/avspeechsynthesizer/isspeaking
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/isspeaking
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isSpeaking

*Instance Property*

A Boolean value that indicates whether the speech synthesizer is speaking or is in a paused state and has utterances to speak.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isSpeaking: Bool { get }
```

## Discussion

If `true`, the synthesizer is speaking or is in a paused state with utterances in its queue. If `false`, the synthesizer isn’t speaking and it doesn’t have any utterances in its queue.

## See Also

### Inspecting a speech synthesizer

- [`isPaused`](ispaused.md) — A Boolean value that indicates whether a speech synthesizer is in a paused state.
