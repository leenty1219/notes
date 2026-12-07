---
title: "Audio engine"
path: /documentation/avfaudio/audio-engine
url: https://developer.apple.com/documentation/avfaudio/audio-engine
kind: collectionGroup
module: AVFAudio
---

# Audio engine

*API Collection*

Perform advanced real-time and offline audio processing, implement 3D spatialization, and work with MIDI and samplers.

## Overview

The audio engine provides a powerful, feature-rich API to simplify audio generation, processing, and input/output tasks. The engine contains a group of nodes that connect to form an audio signal processing chain. These nodes perform a variety of tasks on a signal before rendering to an output destination.

Audio Engine helps you achieve simple, as well as complex, audio processing tasks. With Audio Engine, your apps can:

- Play audio using files and buffers
- Capture audio at any point during the processing chain
- Add built-in effects like reverb, delay, distortion, and your custom effects
- Perform stereo and 3D mixing
- Provide MIDI playback and control over sampler instruments

## Topics

### Engine and nodes

- [Using voice processing](using-voice-processing.md) — Add voice-processing capabilities to your app by using audio engine.
- [`AVAudioEngine`](avaudioengine.md) — An object that manages a graph of audio nodes, controls playback, and configures real-time rendering constraints.
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

### Scheduled playback

- [Building an audio sequencer to arrange and play clips](building-an-audio-sequencer-to-arrange-and-play-clips.md) — Synchronize audio loops with a main tempo by creating a real-time clip launcher.
- [Playing custom audio with your own player](playing-custom-audio-with-your-own-player.md) — Construct an audio player to play your custom audio data, and optionally take advantage of the advanced features of AirPlay 2.
- [`AVAudioPlayerNode`](avaudioplayernode.md) — An object for scheduling the playback of buffers or segments of audio files.

### MIDI sequencing and instruments

- [`AVAudioSequencer`](avaudiosequencer.md) — An object that plays audio from a collection of MIDI events the system organizes into music tracks.
- [`AVAudioUnitSampler`](avaudiounitsampler.md) — An object that you configure with one or more instrument samples, based on Apple’s Sampler audio unit.
- [`AVMIDIEventListBlock`](avmidieventlistblock.md)

### Audio mixing

- [`AVAudioMixerNode`](avaudiomixernode.md) — An object that takes any number of inputs and converts them into a single output.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.

### Audio Unit plug-ins and effects

- [Creating custom audio effects](creating-custom-audio-effects.md) — Add custom audio-effect processing to apps like Logic Pro X and GarageBand by creating Audio Unit (AU) plug-ins.
- [Audio Unit plug-ins](audio-units.md) — Add built-in and custom Audio Unit plug-ins to an audio engine to process, generate, and play audio.

### Custom and offline rendering

- [Building a signal generator](building-a-signal-generator.md) — Generate audio signals using an audio source node and a custom render callback.
- [Performing offline audio processing](performing-offline-audio-processing.md) — Add offline audio processing features to your app by enabling offline manual rendering mode.
- [`AVAudioSourceNode`](avaudiosourcenode.md) — An object that supplies audio data.
- [`AVAudioSinkNode`](avaudiosinknode.md) — An object that receives audio data.

### Spatial audio

- [`AVAudioEnvironmentNode`](avaudioenvironmentnode.md) — An object that simulates a 3D audio environment.
- [`AVAudioEnvironmentDistanceAttenuationParameters`](avaudioenvironmentdistanceattenuationparameters.md) — An object that specifies the amount of attenuation distance, the gradual loss in audio intensity, and other characteristics.
- [`AVAudioEnvironmentReverbParameters`](avaudioenvironmentreverbparameters.md) — A class that encapsulates the parameters that you use to control the reverb of the environment node class.
- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.

### Positions and orientations

- [`AVAudio3DPoint`](avaudio3dpoint.md) — A structure that represents a point in 3D space.
- [`AVAudio3DVector`](avaudio3dvector.md) — A structure that represents a vector in 3D space, in degrees.
- [`AVAudio3DVectorOrientation`](avaudio3dvectororientation.md) — A structure that represents two orthogonal vectors that describe the orientation of the listener in 3D space.
- [`AVAudio3DAngularOrientation`](avaudio3dangularorientation.md) — A structure that represents the angular orientation of the listener in 3D space.
