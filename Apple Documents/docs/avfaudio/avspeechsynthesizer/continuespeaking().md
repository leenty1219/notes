---
title: "continueSpeaking()"
path: /documentation/avfaudio/avspeechsynthesizer/continuespeaking()
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer/continuespeaking()
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# continueSpeaking()

*Instance Method*

Resumes speech from its paused point.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func continueSpeaking() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if speech resumes; otherwise, [`false`](../../swift/false.md).

## Discussion

This method only has an effect if the speech synthesizer is in a paused state.

## See Also

### Controlling speech

- [`speak(_:)`](speak(__)~01bb94.md) — Adds the utterance you specify to the speech synthesizer’s queue.
- [`pauseSpeaking(at:)`](pausespeaking(at_)~74e347.md) — Pauses speech at the boundary you specify.
- [`stopSpeaking(at:)`](stopspeaking(at_)~10ad59.md) — Stops speech at the boundary you specify.
- [`AVSpeechBoundary`](../avspeechboundary.md) — Specifies when to pause or stop speech.
