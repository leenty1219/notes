---
title: "stopSpeaking(at:)"
path: /documentation/avfaudio/avspeechsynthesizer/stopspeaking(at:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/stopspeaking(at:)
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# stopSpeaking(at:)

*Instance Method*

Stops speech at the boundary you specify.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func stopSpeaking(at boundary: AVSpeechBoundary) -> Bool
```

## Parameters

- `boundary`: An enumeration that describes whether to stop speech immediately or only after the synthesizer finishes speaking the current word.

## Return Value

[`true`](../../swift/true.md) if speech stops; otherwise, [`false`](../../swift/false.md).

## Discussion

Unlike pausing a speech synthesizer, which can resume after a pause, stopping the synthesizer immediately cancels speech and removes all unspoken utterances from the synthesizer’s queue.

## See Also

### Controlling speech

- [`speak(_:)`](speak(__)~01bb94.md) — Adds the utterance you specify to the speech synthesizer’s queue.
- [`continueSpeaking()`](continuespeaking().md) — Resumes speech from its paused point.
- [`pauseSpeaking(at:)`](pausespeaking(at_)~74e347.md) — Pauses speech at the boundary you specify.
- [`AVSpeechBoundary`](../avspeechboundary.md) — Specifies when to pause or stop speech.
