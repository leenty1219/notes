---
title: "AVAudioNode"
path: /documentation/avfaudio/avaudionode
url: https://developer.apple.com/documentation/avfaudio/avaudionode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioNode

*Class*

An object you use for audio generation, processing, or an I/O block.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioNode
```

## Overview

An [`AVAudioEngine`](avaudioengine.md) object contains instances of audio nodes that you attach, and this base class provides common functionality. Instances of this class don’t provide useful functionality until you attach them to an engine.

Nodes have input and output busses that serve as connection points. For example, an effect has one input bus and one output bus, and a mixer has multiple input busses and one output bus.

A bus contains a format the framework expresses in terms of sample rate and channel count. Formats must match exactly when making connections between nodes, excluding [`AVAudioMixerNode`](avaudiomixernode.md) and [`AVAudioOutputNode`](avaudiooutputnode.md).

## Topics

### Inspecting input buses

- [`AVAudioNodeBus`](avaudionodebus.md) — The index of a bus on an audio node.
- [`inputFormat(forBus:)`](avaudionode/inputformat(forbus_)~ca9302.md) — Gets the input format for the bus you specify.
- [`name(forInputBus:)`](avaudionode/name(forinputbus_)~73dd9e.md) — Gets the name of the input bus you specify.
- [`numberOfInputs`](avaudionode/numberofinputs.md) — The number of input busses for the node.

### Inspecting output buses

- [`outputFormat(forBus:)`](avaudionode/outputformat(forbus_)~eba5c3.md) — Retrieves the output format for the bus you specify.
- [`name(forOutputBus:)`](avaudionode/name(foroutputbus_)~1e1e5d.md) — Retrieves the name of the output bus you specify.
- [`numberOfOutputs`](avaudionode/numberofoutputs.md) — The number of output busses for the node.

### Managing audio taps

- [`installAudioTap(onBus:bufferSize:format:tapProvider:)`](avaudionode/installaudiotap(onbus_buffersize_format_tapprovider_)~8464ab.md) — Install a tap on a bus using a sendable block
- [`installTap(onBus:bufferSize:format:block:)`](avaudionode/installtap(onbus_buffersize_format_block_)~0f7545.md) — Installs an audio tap on a bus you specify to record, monitor, and observe the output of the node. *(deprecated)*
- [`removeTap(onBus:)`](avaudionode/removetap(onbus_)~9b5309.md) — Removes an audio tap on a bus you specify.
- [`AVAudioNodeTapBlock`](avaudionodetapblock.md) — The block that receives copies of the output of an audio node.

### Getting the owning engine

- [`engine`](avaudionode/engine.md) — The audio engine that manages the node, if any.

### Getting the last render time

- [`lastRenderTime`](avaudionode/lastrendertime.md) — The most recent render time.

### Getting audio node properties

- [`withAUAudioUnit(_:)`](avaudionode/withauaudiounit(__)~f1902e.md) — Provides scoped access to the node’s AUAudioUnit
- [`auAudioUnit`](avaudionode/auaudiounit-1gu8g.md) — An audio unit object that wraps or underlies the implementation’s audio unit. *(deprecated)*
- [`latency`](avaudionode/latency.md) — The processing latency of the node, in seconds.
- [`outputPresentationLatency`](avaudionode/outputpresentationlatency.md) — The maximum render pipeline latency downstream of the node, in seconds.

### Resetting the audio node

- [`reset()`](avaudionode/reset().md) — Clears a unit’s previous processing state.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) — An object that simulates a 3D audio environment.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioMixerNode`](avaudiomixernode.md) — An object that takes any number of inputs and converts them into a single output.
- [`AVAudioPlayerNode`](avaudioplayernode.md) — An object for scheduling the playback of buffers or segments of audio files.
- [`AVAudioSinkNode`](avaudiosinknode.md) — An object that receives audio data.
- [`AVAudioSourceNode`](avaudiosourcenode.md) — An object that supplies audio data.
- [`AVAudioUnit`](avaudiounit.md) — A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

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
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
