---
title: "AVAudioSourceNode"
path: /documentation/avfaudio/avaudiosourcenode
url: https://developer.apple.com/documentation/avfaudio/avaudiosourcenode
kind: class
module: AVFAudio
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVAudioSourceNode

*Class*

An object that supplies audio data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVAudioSourceNode
```

## Overview

The `AVAudioSourceNode` class allows for supplying audio data for rendering through [`AVAudioSourceNodeRenderBlock`](avaudiosourcenoderenderblock.md). It’s a convenient method for delievering audio data instead of setting the input callback on an audio unit with `kAudioUnitProperty_SetRenderCallback`.

## Topics

### Creating an audio source node

- [`AVAudioSourceNodeRenderBlock`](avaudiosourcenoderenderblock.md) — A block that supplies audio data to an audio source node.
- [`init(renderBlock:)`](avaudiosourcenode/init(renderblock_)~ca0cec.md) — Creates an audio source node with a block that supplies audio data.
- [`init(format:renderBlock:)`](avaudiosourcenode/init(format_renderblock_)~89a0cd.md) — Creates an audio source node with the audio format and a block that supplies audio data.

## Relationships

### Inherits From

- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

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

### Custom and offline rendering

- [Building a signal generator](building-a-signal-generator.md) — Generate audio signals using an audio source node and a custom render callback.
- [Performing offline audio processing](performing-offline-audio-processing.md) — Add offline audio processing features to your app by enabling offline manual rendering mode.
- [`AVAudioSinkNode`](avaudiosinknode.md) — An object that receives audio data.
