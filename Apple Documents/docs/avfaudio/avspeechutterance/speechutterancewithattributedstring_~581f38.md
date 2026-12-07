---
title: "speechUtteranceWithAttributedString:"
path: /documentation/avfaudio/avspeechutterance/speechutterancewithattributedstring:
url: https://developer.apple.com/documentation/avfaudio/avspeechutterance/speechutterancewithattributedstring:
kind: method
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# speechUtteranceWithAttributedString:

*Type Method*

Creates an utterance with the attributed text string that you specify for the speech synthesizer to speak.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
+ (instancetype) speechUtteranceWithAttributedString:(NSAttributedString *) string;
```

## Parameters

- `string`: A string that contains the text to speak.

## Return Value

An [`AVSpeechUtterance`](../avspeechutterance.md) object that can speak the specified text.

## Discussion

To speak the text, pass the utterance to an instance of [`AVSpeechSynthesizer`](../avspeechsynthesizer.md).

## See Also

### Creating an utterance

- [`init(string:)`](init(string_)~61b880.md) — Creates an utterance with the text string that you specify for the speech synthesizer to speak.
- [`speechUtteranceWithString:`](speechutterancewithstring_~92b291.md) — Creates an utterance with the text string that you specify for the speech synthesizer to speak.
- [`init(attributedString:)`](init(attributedstring_)~4f71b3.md) — Creates an utterance with the attributed text string that you specify for the speech synthesizer to speak.
- [`AVSpeechSynthesisIPANotationAttribute`](../avspeechsynthesisipanotationattribute.md) — A string that contains International Phonetic Alphabet (IPA) symbols the speech synthesizer uses to control pronunciation of certain words or phrases.
- [`speechUtteranceWithSSMLRepresentation:`](speechutterancewithssmlrepresentation_~ca4d90.md) — Returns a new speech utterance with an Speech Synthesis Markup Language (SSML) string.
- [`init(ssmlRepresentation:)`](init(ssmlrepresentation_)-8zam9~5d5388.md) — Creates a speech utterance with an Speech Synthesis Markup Language (SSML) string.
