---
title: "AVSpeechSynthesisProviderAudioUnit"
path: /documentation/avfaudio/avspeechsynthesisprovideraudiounit
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesisprovideraudiounit
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVSpeechSynthesisProviderAudioUnit

*Class*

An object that generates speech from text.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVSpeechSynthesisProviderAudioUnit
```

## Overview

Use a speech synthesizer audio unit to generate audio buffers that contain speech for a given voice and speech markup. The audio unit receives an [`AVSpeechSynthesisProviderRequest`](avspeechsynthesisproviderrequest.md) as input, and extracts audio buffers through the render block.

Use [`speechSynthesisOutputMetadataBlock`](avspeechsynthesisprovideraudiounit/speechsynthesisoutputmetadatablock.md) to provide metadata as an array of [`AVSpeechSynthesisMarker`](avspeechsynthesismarker.md).

The system scans and loads voices for audio unit extensions of this type, and the voices it provides are available for use in [`AVSpeechSynthesizer`](avspeechsynthesizer.md) and accessibility technologies like VoiceOver and Speak Screen.

> **Important**
>
>  Network access isn’t allowed in speech synthesizers.

## Topics

### Rendering speech

- [`synthesizeSpeechRequest(_:)`](avspeechsynthesisprovideraudiounit/synthesizespeechrequest(__)~8da49e.md) — Sets the text to synthesize and the voice to use.
- [`AVSpeechSynthesisProviderRequest`](avspeechsynthesisproviderrequest.md) — An object that represents the text to synthesize and the voice to use.

### Supplying metadata

- [`AVSpeechSynthesisProviderOutputBlock`](avspeechsynthesisprovideroutputblock.md) — A type that represents the method for sending marker information to the host.
- [`speechSynthesisOutputMetadataBlock`](avspeechsynthesisprovideraudiounit/speechsynthesisoutputmetadatablock.md) — A block that subclasses use to send marker information to the host.

### Getting and setting voices

- [`speechVoices`](avspeechsynthesisprovideraudiounit/speechvoices.md) — A list of voices the audio unit provides to the system.
- [`AVSpeechSynthesisProviderVoice`](avspeechsynthesisprovidervoice.md) — An object that represents a voice that an audio unit provides to its host.

### Cancelling a request

- [`cancelSpeechRequest()`](avspeechsynthesisprovideraudiounit/cancelspeechrequest().md) — Informs the audio unit to discard the speech request.

## Relationships

### Inherits From

- [`AUAudioUnit`](../audiotoolbox/auaudiounit.md) — A class that defines a host’s interface to an audio unit.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Speech synthesis Audio Unit

- [Creating a custom speech synthesizer](creating-a-custom-speech-synthesizer.md) — Use your custom voices to synthesize speech by building a speech synthesis provider.
