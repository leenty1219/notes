---
title: "AVAudioOutputNode"
path: /documentation/avfaudio/avaudiooutputnode
url: https://developer.apple.com/documentation/avfaudio/avaudiooutputnode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioOutputNode

*Class*

An object that connects to the system’s audio output.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioOutputNode
```

## Overview

This node connects to the system’s audio output when rendering to or from an audio device. This node performs output in response to client’s requests when the engine is in manual rendering mode.

This audio node has one element. The format of the output scope reflects:

- The audio hardware sample rate and channel count when it connects to the hardware.
- The engine’s manual rendering mode output format (see [`manualRenderingFormat`](avaudioengine/manualrenderingformat.md)).

The format of the input scope is initially the same as that of the output, but you may set it to a different format, in which case the audio node converts.

> **Important**
>
>  This class has no methods of its own. It overrides methods that its base classes define.

## Topics

### Configuring the Spatial Audio experience

- [`intendedSpatialExperience`](avaudiooutputnode/intendedspatialexperience-3ts59.md) — The intended spatial experience for this output node.

## Relationships

### Inherits From

- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.

### Conforms To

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
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.
