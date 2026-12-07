---
title: "ssmlRepresentation"
path: /documentation/avfaudio/avspeechsynthesisproviderrequest/ssmlrepresentation
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisproviderrequest/ssmlrepresentation
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ssmlRepresentation

*Instance Property*

The description of the text to synthesize.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var ssmlRepresentation: String { get }
```

## Discussion

The Speech Synthesis Markup Language describes the speech synthesis attributes for the customization of pitch, rate, intonation, and more.

## See Also

### Inspecting a request

- [`voice`](voice.md) — The voice to use in the speech request.
- [`AVSpeechSynthesisProviderVoice`](../avspeechsynthesisprovidervoice.md) — An object that represents a voice that an audio unit provides to its host.
