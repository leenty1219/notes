---
title: "AVAudioStereoMixing"
path: /documentation/avfaudio/avaudiostereomixing
url: https://developer.apple.com/documentation/avfaudio/avaudiostereomixing
kind: protocol
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioStereoMixing

*Protocol*

A protocol that defines stereo mixing properties a mixer uses.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol AVAudioStereoMixing : NSObjectProtocol, Sendable
```

## Overview

> **Important**
>
>  The [`AVAudioMixing`](avaudiomixing.md) protocol adopts this protocol. As a result, many classes also inherit this protocol by adopting `AVAudioMixing`.

## Topics

### Adjusting the stereo pan

- [`pan`](avaudiostereomixing/pan.md) — The bus’s stereo pan.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.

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
