---
title: "AVAudioSession.Mode"
path: /documentation/avfaudio/avaudiosession/mode-swift.struct
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/mode-swift.struct
kind: struct
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.Mode

*Structure*

Audio session mode identifiers.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
struct Mode
```

## Overview

While categories set the base behaviors for your app, you use modes to assign specialized behavior to an audio session category.

> **Important**
>
>  Specifying a mode that the audio session category doesn’t support, such as setting the [`gameChat`](mode-swift.struct/gamechat.md) mode for the [`multiRoute`](category-swift.struct/multiroute.md) category, results in the audio session using the [`default`](mode-swift.struct/default.md) mode behavior.

## Topics

### Creating a mode

- [`init(rawValue:)`](mode-swift.struct/init(rawvalue_)~856649.md) — Creates a new instance with the raw value you specify.

### Getting standard session modes

- [`default`](mode-swift.struct/default.md) — The default audio session mode.
- [`dualRoute`](mode-swift.struct/dualroute.md) — A mode that provides simultaneous use of the built-in microphone/speaker and a secondary audio device that supports input and output.
- [`gameChat`](mode-swift.struct/gamechat.md) — A mode that the GameKit framework sets on behalf of an application that uses GameKit’s voice chat service.
- [`measurement`](mode-swift.struct/measurement.md) — A mode that indicates that your app is performing measurement of audio input or output.
- [`moviePlayback`](mode-swift.struct/movieplayback.md) — A mode that indicates that your app is playing back movie content.
- [`shortFormVideo`](mode-swift.struct/shortformvideo.md) — Appropriate for applications playing short-form video content.
- [`spokenAudio`](mode-swift.struct/spokenaudio.md) — A mode used for continuous spoken audio to pause the audio when another app plays a short audio prompt.
- [`videoChat`](mode-swift.struct/videochat.md) — A mode that indicates that your app is engaging in online video conferencing.
- [`videoRecording`](mode-swift.struct/videorecording.md) — A mode that indicates that your app is recording a movie.
- [`voiceChat`](mode-swift.struct/voicechat.md) — A mode that indicates that your app is performing two-way voice communication, such as using Voice over Internet Protocol (VoIP).
- [`voicePrompt`](mode-swift.struct/voiceprompt.md) — A mode that indicates that your app plays audio using text-to-speech.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting mode configuration

- [`mode`](mode-swift.property.md) — The current audio session’s mode.
- [`availableModes`](availablemodes.md) — The audio session modes available on the device.
