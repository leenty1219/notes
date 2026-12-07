---
title: "init(identifier:)"
path: /documentation/avfaudio/avspeechsynthesisvoice/init(identifier:)
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisvoice/init(identifier:)
kind: init
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(identifier:)

*Initializer*

Retrieves a voice for the identifier you specify.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(identifier: String)
```

## Parameters

- `identifier`: The unique identifier for a voice.

## Return Value

A voice for the specified identifier if the identifier is valid and the voice is available on the device; otherwise, `nil`.

## See Also

### Creating a voice

- [`init(language:)`](init(language_)~0e30ba.md) — Retrieves a voice for the BCP 47 code language code you specify.
- [`speechVoices()`](speechvoices().md) — Retrieves all available voices on the device.
- [`AVSpeechSynthesisVoiceIdentifierAlex`](../avspeechsynthesisvoiceidentifieralex.md) — The voice that the system identifies as Alex.
