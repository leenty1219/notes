---
title: "AVAudioMixing"
path: /documentation/avfaudio/avaudiomixing
url: https://developer.apple.com/documentation/avfaudio/avaudiomixing
kind: protocol
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioMixing

*Protocol*

A collection of properties that are applicable to the input bus of a mixer node.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol AVAudioMixing : AVAudio3DMixing, AVAudioStereoMixing
```

## Overview

Nodes that conform to the `AVAudioMixing` protocol can talk to a mixer node downstream. This is specific to the classes [`AVAudioMixerNode`](avaudiomixernode.md) and [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md). Effect nodes can’t talk to their downstream mixer.

When connecting a source node, the properties that this protocol defines apply to the respective input bus of the mixer.

You can change the state of properties before connecting a source node to the mixer. The system caches your changes and applies them upon connection. It caches the properties again after disconnection.

Source nodes maintain mixing settings when switching between different mixers. For example, an [`AVAudioPlayerNode`](avaudioplayernode.md), in a gaming scenario, can set up 3D mixing settings and then move from one environment to another.

> **Important**
>
>  Several classes adopt the `AVAudioMixing` protocol. The protocol itself conforms to [`AVAudio3DMixing`](avaudio3dmixing.md) and [`AVAudioStereoMixing`](avaudiostereomixing.md). Classes that conform to `AVAudioMixing` also conform to those protocols.

## Topics

### Defining mixing properties

- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.

### Getting and setting the destination

- [`AVAudioMixingDestination`](avaudiomixingdestination.md) — An object that represents a connection to a mixer node from a node that conforms to the audio mixing protocol.
- [`destination(forMixer:bus:)`](avaudiomixing/destination(formixer_bus_)~076f46.md) — Gets the audio mixing destination object that corresponds to the specified mixer node and input bus.

### Adjusting the bus volume

- [`volume`](avaudiomixing/volume.md) — The bus’s input volume.

## Relationships

### Inherits From

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) — An object that simulates a 3D audio environment.
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioMixerNode`](avaudiomixernode.md) — An object that takes any number of inputs and converts them into a single output.
- [`AVAudioMixingDestination`](avaudiomixingdestination.md) — An object that represents a connection to a mixer node from a node that conforms to the audio mixing protocol.
- [`AVAudioPlayerNode`](avaudioplayernode.md) — An object for scheduling the playback of buffers or segments of audio files.
- [`AVAudioSourceNode`](avaudiosourcenode.md) — An object that supplies audio data.
- [`AVAudioUnitGenerator`](avaudiounitgenerator.md) — An object that generates audio output.
- [`AVAudioUnitMIDIInstrument`](avaudiounitmidiinstrument.md) — An object that represents music devices or remote instruments.
- [`AVAudioUnitSampler`](avaudiounitsampler.md) — An object that you configure with one or more instrument samples, based on Apple’s Sampler audio unit.

## See Also

### Audio mixing

- [`AVAudioMixerNode`](avaudiomixernode.md) — An object that takes any number of inputs and converts them into a single output.
