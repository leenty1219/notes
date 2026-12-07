---
title: "AVSpeechSynthesizer"
path: /documentation/avfaudio/avspeechsynthesizer
url: https://developer.apple.com/documentation/avfaudio/avspeechsynthesizer
kind: class
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVSpeechSynthesizer

*Class*

An object that produces synthesized speech from text utterances and enables monitoring or controlling of ongoing speech.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class AVSpeechSynthesizer
```

## Overview

To speak some text, create an [`AVSpeechUtterance`](avspeechutterance.md) instance that contains the text and pass it to [`speak(_:)`](avspeechsynthesizer/speak(__)~01bb94.md) on a speech synthesizer instance. You can optionally also retrieve an [`AVSpeechSynthesisVoice`](avspeechsynthesisvoice.md) and set it on the utterance’s [`voice`](avspeechutterance/voice.md) property to have the speech synthesizer use that voice when speaking the utterance’s text.

The speech synthesizer maintains a queue of utterances that it speaks. If the synthesizer isn’t speaking, calling [`speak(_:)`](avspeechsynthesizer/speak(__)~01bb94.md) begins speaking that utterance either immediately or after pausing for its [`preUtteranceDelay`](avspeechutterance/preutterancedelay.md), if necessary. If the synthesizer is speaking, the synthesizer adds utterances to a queue and speaks them in the order it receives them.

After speech begins, you can use the synthesizer object to pause or stop speech. After pausing, you can resume the speech from its paused point or stop the speech entirely and remove all remaining utterances in the queue.

You can monitor the speech synthesizer by examining its [`isSpeaking`](avspeechsynthesizer/isspeaking.md) and [`isPaused`](avspeechsynthesizer/ispaused.md) properties, or by setting a delegate that conforms to [`AVSpeechSynthesizerDelegate`](avspeechsynthesizerdelegate.md). The delegate receives significant events as they occur during speech synthesis.

An `AVSpeechSynthesizer` also controls the route where the speech plays. For more information, see Directing speech output.

> **Note**
>
>  The system doesn’t automatically retain the speech synthesizer, so you need to manually retain it until speech concludes.

## Topics

### Controlling speech

- [`speak(_:)`](avspeechsynthesizer/speak(__)~01bb94.md) — Adds the utterance you specify to the speech synthesizer’s queue.
- [`continueSpeaking()`](avspeechsynthesizer/continuespeaking().md) — Resumes speech from its paused point.
- [`pauseSpeaking(at:)`](avspeechsynthesizer/pausespeaking(at_)~74e347.md) — Pauses speech at the boundary you specify.
- [`stopSpeaking(at:)`](avspeechsynthesizer/stopspeaking(at_)~10ad59.md) — Stops speech at the boundary you specify.
- [`AVSpeechBoundary`](avspeechboundary.md) — Specifies when to pause or stop speech.

### Inspecting a speech synthesizer

- [`isSpeaking`](avspeechsynthesizer/isspeaking.md) — A Boolean value that indicates whether the speech synthesizer is speaking or is in a paused state and has utterances to speak.
- [`isPaused`](avspeechsynthesizer/ispaused.md) — A Boolean value that indicates whether a speech synthesizer is in a paused state.

### Managing the delegate

- [`delegate`](avspeechsynthesizer/delegate.md) — The delegate object for the speech synthesizer.
- [`AVSpeechSynthesizerDelegate`](avspeechsynthesizerdelegate.md) — A delegate protocol that contains optional methods you can implement to respond to events that occur during speech synthesis.

### Directing speech output

- [`usesApplicationAudioSession`](avspeechsynthesizer/usesapplicationaudiosession.md) — A Boolean value that specifies whether the app manages the audio session.
- [`mixToTelephonyUplink`](avspeechsynthesizer/mixtotelephonyuplink.md) — A Boolean value that specifies whether to send synthesized speech to an active call.
- [`outputChannels`](avspeechsynthesizer/outputchannels.md) — An array of audio session channels to route generated speech.
- [`write(_:toBufferCallback:)`](avspeechsynthesizer/write(__tobuffercallback_)~578102.md) — Generates speech for the utterance and invokes the callback with the audio buffer.
- [`AVSpeechSynthesizer.BufferCallback`](avspeechsynthesizer/buffercallback.md) — A type that defines a callback that receives a buffer of generated speech.
- [`write(_:toBufferCallback:toMarkerCallback:)`](avspeechsynthesizer/write(__tobuffercallback_tomarkercallback_)~067406.md) — Generates audio buffers and associated metadata for storage or further speech synthesis processing.
- [`AVSpeechSynthesizer.MarkerCallback`](avspeechsynthesizer/markercallback.md) — A type that defines a callback that receives speech markers.
- [`AVSpeechSynthesisMarker`](avspeechsynthesismarker.md) — An object that contains information about the synthesized audio.

### Enabling personal voices

- [`personalVoiceAuthorizationStatus`](avspeechsynthesizer/personalvoiceauthorizationstatus-swift.type.property.md) — Your app’s authorization to use personal voices.
- [`availableVoicesDidChangeNotification`](avspeechsynthesizer/availablevoicesdidchangenotification.md) — A notification that indicates a change in available voices for speech synthesis.
- [`requestPersonalVoiceAuthorization(completionHandler:)`](avspeechsynthesizer/requestpersonalvoiceauthorization(completionhandler_)~02c8bb.md) — Prompts the user to authorize your app to use personal voices.
- [`AVSpeechSynthesizer.PersonalVoiceAuthorizationStatus`](avspeechsynthesizer/personalvoiceauthorizationstatus-swift.enum.md) — An enumeration that models the personal voices authorization status.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
