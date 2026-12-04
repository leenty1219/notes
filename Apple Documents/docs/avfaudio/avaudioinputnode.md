---
title: "AVAudioInputNode"
path: /documentation/avfaudio/avaudioinputnode
url: https://developer.apple.com/documentation/avfaudio/avaudioinputnode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioInputNode

*Class*

An object that connects to the system’s audio input.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class AVAudioInputNode
```

## Overview

This node connects to the system’s audio input when rendering to or from an audio device. In manual rendering mode, this node supplies input data to the engine.

This audio node has one element. The format of the input scope reflects:

- The audio hardware sample rate and channel count when it connects to hardware.
- The format of the PCM audio data that the node supplies to the engine in manual rendering mode. For more information, see [`setManualRenderingInputPCMFormat(_:inputBlock:)`](avaudioinputnode/setmanualrenderinginputpcmformat(__inputblock_)~d8243a.md)

When rendering from an audio device, the input node doesn’t support format conversion. In this case, the format of the output scope must be the same as the input and the formats for all nodes connected to the input chain.

In manual rendering mode, the format of the output scope is initially the same as the input, but you may set it to a different format, which converts the node.

> **Important**
>
>  This class has no methods of its own. It implements the methods that the [`AVAudioMixing`](avaudiomixing.md) protocol defines, as well as those of the [`AVAudio3DMixing`](avaudio3dmixing.md) protocol, which the [`AVAudioMixing`](avaudiomixing.md) protocol adopts. For more information, see [`AVAudioMixing`](avaudiomixing.md) and [`AVAudio3DMixing`](avaudio3dmixing.md).

## Topics

### Supplying manual rendering input

- [`setManualRenderingInputPCMFormat(_:inputBlock:)`](avaudioinputnode/setmanualrenderinginputpcmformat(__inputblock_)~d8243a.md) — Supplies the data through the input node to the engine while operating in the manual rendering mode.
- [`AVAudioIONodeInputBlock`](avaudioionodeinputblock.md) — The type that represents a block to render operation calls to get input data when in manual rendering mode.

### Configuring voice processing

- [`isVoiceProcessingInputMuted`](avaudioinputnode/isvoiceprocessinginputmuted.md) — A Boolean that indicates whether the input of the voice processing unit is in a muted state.
- [`isVoiceProcessingBypassed`](avaudioinputnode/isvoiceprocessingbypassed.md) — A Boolean that indicates whether the node bypasses all microphone uplink processing of the voice-processing unit.
- [`isVoiceProcessingAGCEnabled`](avaudioinputnode/isvoiceprocessingagcenabled.md) — A Boolean that indicates whether automatic gain control on the processed microphone uplink signal is active.
- [`voiceProcessingOtherAudioDuckingConfiguration`](avaudioinputnode/voiceprocessingotheraudioduckingconfiguration.md) — The ducking configuration of nonvoice audio.
- [`AVAudioVoiceProcessingOtherAudioDuckingConfiguration`](avaudiovoiceprocessingotheraudioduckingconfiguration.md) — The configuration of ducking non-voice audio.

### Handling muted speech events

- [`setMutedSpeechActivityEventListener(_:)`](avaudioinputnode/setmutedspeechactivityeventlistener(__)~401dbd.md)
- [`AVAudioVoiceProcessingSpeechActivityEvent`](avaudiovoiceprocessingspeechactivityevent.md) — Types of speech activity events.

## Relationships

### Inherits From

- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.

### Conforms To

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Engine and nodes

- [Using voice processing](using-voice-processing.md) — Add voice-processing capabilities to your app by using audio engine.
- [`AVAudioEngine`](avaudioengine.md) — An object that manages a graph of audio nodes, controls playback, and configures real-time rendering constraints.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.
