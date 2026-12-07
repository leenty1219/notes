---
title: "setMutedSpeechActivityEventListener(_:)"
path: /documentation/avfaudio/avaudioinputnode/setmutedspeechactivityeventlistener(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudioinputnode/setmutedspeechactivityeventlistener(_:)
kind: method
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# setMutedSpeechActivityEventListener(_:)

*Instance Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
func setMutedSpeechActivityEventListener(_ listenerBlock: (@Sendable (AVAudioVoiceProcessingSpeechActivityEvent) -> Void)?) -> Bool
```

## See Also

### Handling muted speech events

- [`AVAudioVoiceProcessingSpeechActivityEvent`](../avaudiovoiceprocessingspeechactivityevent.md) — Types of speech activity events.
