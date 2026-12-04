---
title: "speak(_:)"
path: /documentation/avfaudio/avspeechsynthesizer/speak(_:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/speak(_:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# speak(_:)

*Instance Method*

Adds the utterance you specify to the speech synthesizer’s queue.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func speak(_ utterance: AVSpeechUtterance)
```

## Parameters

- `utterance`: An [`AVSpeechUtterance`](../avspeechutterance.md) instance that contains text to speak.

## Discussion

> **Warning**
>
>  Attempting to enqueue the same utterance more than once throws an exception.

## See Also

### Controlling speech

- [`continueSpeaking()`](continuespeaking().md) — Resumes speech from its paused point.
- [`pauseSpeaking(at:)`](pausespeaking(at_)~74e347.md) — Pauses speech at the boundary you specify.
- [`stopSpeaking(at:)`](stopspeaking(at_)~10ad59.md) — Stops speech at the boundary you specify.
- [`AVSpeechBoundary`](../avspeechboundary.md) — Specifies when to pause or stop speech.
