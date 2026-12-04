---
title: "speechVoices()"
path: /documentation/avfaudio/avspeechsynthesisvoice/speechvoices()
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoice/speechvoices()
kind: method
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# speechVoices()

*Type Method*

Retrieves all available voices on the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func speechVoices() -> [AVSpeechSynthesisVoice]
```

## Return Value

An array of voices.

## Discussion

Use the [`language`](language.md) property to identify each voice by its language and locale.

## See Also

### Creating a voice

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Retrieves a voice for the identifier you specify.
- [`init(language:)`](init(language_)~0e30ba.md) — Retrieves a voice for the BCP 47 code language code you specify.
- [`AVSpeechSynthesisVoiceIdentifierAlex`](../avspeechsynthesisvoiceidentifieralex.md) — The voice that the system identifies as Alex.
