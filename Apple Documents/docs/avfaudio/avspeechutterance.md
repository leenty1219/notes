---
title: "AVSpeechUtterance"
path: /documentation/avfaudio/avspeechutterance
url: https://developer.apple.com/documentation/avfaudio/avspeechutterance
kind: class
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVSpeechUtterance

*Class*

An object that encapsulates the text for speech synthesis and parameters that affect the speech.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class AVSpeechUtterance
```

## Overview

An `AVSpeechUtterance` is the basic unit of speech synthesis.

To synthesize speech, create an `AVSpeechUtterance` instance with text you want a speech synthesizer to speak. Optionally, change the [`voice`](avspeechutterance/voice.md), [`pitchMultiplier`](avspeechutterance/pitchmultiplier.md), [`volume`](avspeechutterance/volume.md), [`rate`](avspeechutterance/rate.md), [`preUtteranceDelay`](avspeechutterance/preutterancedelay.md), or [`postUtteranceDelay`](avspeechutterance/postutterancedelay.md) parameters for the utterance. Pass the utterance to an instance of [`AVSpeechSynthesizer`](avspeechsynthesizer.md) to begin speech, or enqueue the utterance to speak later if the synthesizer is already speaking.

Split a body of text into multiple utterances if you want to apply different speech parameters. For example, you can emphasize a sentence by increasing the pitch and decreasing the rate of that utterance relative to others, or you can introduce pauses between sentences by putting each into an utterance with a leading or trailing delay.

Set and use the [`AVSpeechSynthesizerDelegate`](avspeechsynthesizerdelegate.md) to receive notifications when the synthesizer starts or finishes speaking an utterance. Create an utterance for each meaningful unit in a body of text if you want to receive notifications as its speech progresses.

## Topics

### Creating an utterance

- [`init(string:)`](avspeechutterance/init(string_)~61b880.md) — Creates an utterance with the text string that you specify for the speech synthesizer to speak.
- [`init(attributedString:)`](avspeechutterance/init(attributedstring_)~4f71b3.md) — Creates an utterance with the attributed text string that you specify for the speech synthesizer to speak.
- [`AVSpeechSynthesisIPANotationAttribute`](avspeechsynthesisipanotationattribute.md) — A string that contains International Phonetic Alphabet (IPA) symbols the speech synthesizer uses to control pronunciation of certain words or phrases.
- [`init(ssmlRepresentation:)`](avspeechutterance/init(ssmlrepresentation_)-8zam9~5d5388.md) — Creates a speech utterance with an Speech Synthesis Markup Language (SSML) string.

### Configuring an utterance

- [`voice`](avspeechutterance/voice.md) — The voice the speech synthesizer uses when speaking the utterance.
- [`pitchMultiplier`](avspeechutterance/pitchmultiplier.md) — The baseline pitch the speech synthesizer uses when speaking the utterance.
- [`volume`](avspeechutterance/volume.md) — The volume the speech synthesizer uses when speaking the utterance.
- [`prefersAssistiveTechnologySettings`](avspeechutterance/prefersassistivetechnologysettings.md) — A Boolean that specifies whether assistive technology settings take precedence over the property values of this utterance.

### Configuring utterance timing

- [`rate`](avspeechutterance/rate.md) — The rate the speech synthesizer uses when speaking the utterance.
- [`AVSpeechUtteranceMinimumSpeechRate`](avspeechutteranceminimumspeechrate.md) — The minimum rate the speech synthesizer uses when speaking an utterance.
- [`AVSpeechUtteranceMaximumSpeechRate`](avspeechutterancemaximumspeechrate.md) — The maximum rate the speech synthesizer uses when speaking an utterance.
- [`AVSpeechUtteranceDefaultSpeechRate`](avspeechutterancedefaultspeechrate.md) — The default rate the speech synthesizer uses when speaking an utterance.
- [`preUtteranceDelay`](avspeechutterance/preutterancedelay.md) — The amount of time the speech synthesizer pauses before speaking the utterance.
- [`postUtteranceDelay`](avspeechutterance/postutterancedelay.md) — The amount of time the speech synthesizer pauses after speaking an utterance before handling the next utterance in the queue.

### Inspecting utterance text

- [`speechString`](avspeechutterance/speechstring.md) — A string that contains the text for speech synthesis.
- [`attributedSpeechString`](avspeechutterance/attributedspeechstring.md) — An attributed string that contains the text for speech synthesis.

### Initializers

- [`init(SSMLRepresentation:)`](avspeechutterance/init(ssmlrepresentation_)-2aunp~d67ff3.md)
- [`init(SSMLRepresentation:)`](avspeechutterance/init(ssmlrepresentation_)-7rl77~2bd3e9.md)
- [`init(coder:)`](avspeechutterance/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Spoken text attributes

- [`AVSpeechSynthesisVoice`](avspeechsynthesisvoice.md) — A distinct voice for use in speech synthesis.
