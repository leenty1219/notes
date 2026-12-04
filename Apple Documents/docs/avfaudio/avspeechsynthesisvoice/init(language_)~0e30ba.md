---
title: "init(language:)"
path: /documentation/avfaudio/avspeechsynthesisvoice/init(language:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoice/init(language:)
kind: init
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(language:)

*Initializer*

Retrieves a voice for the BCP 47 code language code you specify.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(language languageCode: String?)
```

## Return Value

A voice for the specified language and locale code if the code is valid; otherwise, `nil`.

## Discussion

- languageCode: A BCP 47 code that identifies the language and locale for a voice.

## Discussion

Pass `nil` for `languageCode` to receive the default voice for the system’s language and region.

## See Also

### Creating a voice

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Retrieves a voice for the identifier you specify.
- [`speechVoices()`](speechvoices().md) — Retrieves all available voices on the device.
- [`AVSpeechSynthesisVoiceIdentifierAlex`](../avspeechsynthesisvoiceidentifieralex.md) — The voice that the system identifies as Alex.
