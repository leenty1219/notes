---
title: "voiceSize"
path: /documentation/avfaudio/avspeechsynthesisprovidervoice/voicesize
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovidervoice/voicesize
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# voiceSize

*Instance Property*

The size of the voice package on disk, in bytes.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var voiceSize: Int64 { get set }
```

## Discussion

This value defaults to `0`.

## See Also

### Inspecting a voice

- [`age`](age.md) — The age of the voice, in years.
- [`gender`](gender.md) — The gender of the voice.
- [`AVSpeechSynthesisVoiceGender`](../avspeechsynthesisvoicegender.md) — The gender for a voice.
- [`identifier`](identifier.md) — The unique identifier for the voice.
- [`name`](name.md) — The localized name of the voice.
- [`primaryLanguages`](primarylanguages.md) — A list of BCP 47 codes that identify the languages the synthesizer uses.
- [`supportedLanguages`](supportedlanguages.md) — A list of BCP 47 codes that identify the languages a voice supports.
- [`version`](version.md) — The version of the voice.
