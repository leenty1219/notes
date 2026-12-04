---
title: "AVFAudio"
path: /documentation/avfaudio
url: https://developer.apple.com/documentation/avfaudio
kind: module
module: AVFAudio
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 9.0+"
---

# AVFAudio

*Framework*

Play, record, and process audio; configure your app’s system audio behavior.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 11.3+, tvOS 14.5+, visionOS 1.0+, watchOS 9.0+

## Topics

### Essentials

- [AVFAudio updates](updates/avfaudio.md) — Learn about important changes to AVFAudio.

### System audio

- [Handling audio interruptions](avfaudio/handling-audio-interruptions.md) — Observe audio session notifications to ensure that your app responds appropriately to interruptions.
- [Responding to audio route changes](avfaudio/responding-to-audio-route-changes.md) — Observe audio session notifications to ensure that your app responds appropriately to route changes.
- [Routing audio to specific devices in multidevice sessions](avfaudio/routing-audio-to-specific-devices-in-multidevice-sessions.md) — Map audio channels to specific devices in multiroute sessions for recording and playback.
- [Adding synthesized speech to calls](avfaudio/adding-synthesized-speech-to-calls.md) — Provide a more accessible experience by adding your app’s audio to a call.
- [Capturing stereo audio from built-In microphones](avfaudio/capturing-stereo-audio-from-built-in-microphones.md) — Configure an iOS device’s built-in microphones to add stereo recording capabilities to your app.
- [`AVAudioSession`](avfaudio/avaudiosession.md) — An object that communicates to the system how you intend to use audio in your app.
- [`AVAudioApplication`](avfaudio/avaudioapplication.md) — An object that manages one or more audio sessions that belong to an app.
- [`AVAudioRoutingArbiter`](avfaudio/avaudioroutingarbiter.md) — An object for configuring macOS apps to participate in AirPods Automatic Switching.

### Basic playback and recording

- [`AVAudioPlayer`](avfaudio/avaudioplayer.md) — An object that plays audio data from a file or buffer.
- [`AVAudioRecorder`](avfaudio/avaudiorecorder.md) — An object that records audio data to a file.
- [`AVMIDIPlayer`](avfaudio/avmidiplayer.md) — An object that plays MIDI data through a system sound module.

### Audio data

- [`AVAudioFile`](avfaudio/avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioPCMBuffer`](avfaudio/avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avfaudio/avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avfaudio/avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avfaudio/avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avfaudio/avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avfaudio/avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avfaudio/avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avfaudio/avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](avfaudio/audio-settings.md) — Configure audio processing settings using standard key and value constants.

### Advanced audio processing

- [Audio engine](avfaudio/audio-engine.md) — Perform advanced real-time and offline audio processing, implement 3D spatialization, and work with MIDI and samplers.

### Speech synthesis

- [Speech synthesis](avfaudio/speech-synthesis.md) — Configure voices to speak strings of text.

### Preprocessor macros

- [Macros](avfaudio/macros.md)
