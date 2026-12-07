---
title: "AVSpeechSynthesisIPANotationAttribute"
path: /documentation/avfaudio/avspeechsynthesisipanotationattribute
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisipanotationattribute
kind: var
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# AVSpeechSynthesisIPANotationAttribute

*Global Variable*

A string that contains International Phonetic Alphabet (IPA) symbols the speech synthesizer uses to control pronunciation of certain words or phrases.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
let AVSpeechSynthesisIPANotationAttribute: String
```

## Discussion

For example, the speech synthesizer uses an `AVSpeechSynthesisIPANotationAttribute` instance to control pronunciation of a proper name.

## See Also

### Creating an utterance

- [`init(string:)`](avspeechutterance/init(string_)~61b880.md) — Creates an utterance with the text string that you specify for the speech synthesizer to speak.
- [`init(attributedString:)`](avspeechutterance/init(attributedstring_)~4f71b3.md) — Creates an utterance with the attributed text string that you specify for the speech synthesizer to speak.
- [`init(ssmlRepresentation:)`](avspeechutterance/init(ssmlrepresentation_)-8zam9~5d5388.md) — Creates a speech utterance with an Speech Synthesis Markup Language (SSML) string.
