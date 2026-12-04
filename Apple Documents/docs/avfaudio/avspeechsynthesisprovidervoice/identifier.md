---
title: "identifier"
path: /documentation/avfaudio/avspeechsynthesisprovidervoice/identifier
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovidervoice/identifier
kind: property
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# identifier

*Instance Property*

The unique identifier for the voice.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var identifier: String { get }
```

## Discussion

Use reverse domain notation to format the identifier. The behavior is undefined unless all voices within an extension have a unique identifier.

## See Also

### Inspecting a voice

- [`age`](age.md) — The age of the voice, in years.
- [`gender`](gender.md) — The gender of the voice.
- [`AVSpeechSynthesisVoiceGender`](../avspeechsynthesisvoicegender.md) — The gender for a voice.
- [`name`](name.md) — The localized name of the voice.
- [`primaryLanguages`](primarylanguages.md) — A list of BCP 47 codes that identify the languages the synthesizer uses.
- [`supportedLanguages`](supportedlanguages.md) — A list of BCP 47 codes that identify the languages a voice supports.
- [`version`](version.md) — The version of the voice.
- [`voiceSize`](voicesize.md) — The size of the voice package on disk, in bytes.
