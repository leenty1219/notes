---
title: "pauseSpeaking(at:)"
path: /documentation/avfaudio/avspeechsynthesizer/pausespeaking(at:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/pausespeaking(at:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# pauseSpeaking(at:)

*Instance Method*

Pauses speech at the boundary you specify.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func pauseSpeaking(at boundary: AVSpeechBoundary) -> Bool
```

## Parameters

- `boundary`: An enumeration that describes whether to pause speech immediately or only after the synthesizer finishes speaking the current word.

## Return Value

[`true`](../../swift/true.md) if speech pauses; otherwise, [`false`](../../swift/false.md).

## Discussion

The `boundary` parameter also affects how the speech synthesizer resumes speaking text after a pause and call to [`continueSpeaking()`](continuespeaking().md). If the boundary is [`AVSpeechBoundary.immediate`](../avspeechboundary/immediate.md), speech resumes from the exact point where it pauses, even if that point occurs in the middle of speaking a word. If the boundary is [`AVSpeechBoundary.word`](../avspeechboundary/word.md), speech resumes from the word that follows the last spoken word where it pauses.

## See Also

### Controlling speech

- [`speak(_:)`](speak(__)~01bb94.md) — Adds the utterance you specify to the speech synthesizer’s queue.
- [`continueSpeaking()`](continuespeaking().md) — Resumes speech from its paused point.
- [`stopSpeaking(at:)`](stopspeaking(at_)~10ad59.md) — Stops speech at the boundary you specify.
- [`AVSpeechBoundary`](../avspeechboundary.md) — Specifies when to pause or stop speech.
