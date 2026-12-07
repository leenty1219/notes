---
title: "AVAudio3DMixing"
path: /documentation/avfaudio/avaudio3dmixing
url: https://developer.apple.com/documentation/avfaudio/avaudio3dmixing
kind: protocol
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudio3DMixing

*Protocol*

A collection of properties that define 3D mixing properties.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVAudio3DMixing : NSObjectProtocol, Sendable
```

## Overview

Only the [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) class implements these properties.

> **Important**
>
>  The [`AVAudioMixing`](avaudiomixing.md) protocol adopts these properties. As a result, many classes inherit this protocol by adopting `AVAudioMixing`.

## Topics

### Getting the 3D mixing parameters

- [`obstruction`](avaudio3dmixing/obstruction.md) — A value that simulates filtering of the direct path of sound due to an obstacle.
- [`occlusion`](avaudio3dmixing/occlusion.md) — A value that simulates filtering of the direct and reverb paths of sound due to an obstacle.
- [`position`](avaudio3dmixing/position.md) — The location of the source in the 3D environment.
- [`rate`](avaudio3dmixing/rate.md) — A value that changes the playback rate of the input signal.
- [`pointSourceInHeadMode`](avaudio3dmixing/pointsourceinheadmode.md) — The in-head mode for a point source.
- [`AVAudio3DMixingPointSourceInHeadMode`](avaudio3dmixingpointsourceinheadmode.md) — The in-head modes for a point source.
- [`reverbBlend`](avaudio3dmixing/reverbblend.md) — A value that controls the blend of dry and reverb processed audio.
- [`sourceMode`](avaudio3dmixing/sourcemode.md) — The source mode for the input bus of the audio environment node.
- [`AVAudio3DMixingSourceMode`](avaudio3dmixingsourcemode.md) — The source modes for the input bus of the audio environment node.

### Choosing a rendering algorithm

- [`renderingAlgorithm`](avaudio3dmixing/renderingalgorithm.md) — The type of rendering algorithm the mixer uses.
- [`AVAudio3DMixingRenderingAlgorithm`](avaudio3dmixingrenderingalgorithm.md) — The types of rendering algorithms available per input bus of the environment node.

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

## See Also

### Spatial audio

- [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) — An object that simulates a 3D audio environment.
- [`AVAudioEnvironmentDistanceAttenuationParameters`](avaudioenvironmentdistanceattenuationparameters.md) — An object that specifies the amount of attenuation distance, the gradual loss in audio intensity, and other characteristics.
- [`AVAudioEnvironmentReverbParameters`](avaudioenvironmentreverbparameters.md) — A class that encapsulates the parameters that you use to control the reverb of the environment node class.
