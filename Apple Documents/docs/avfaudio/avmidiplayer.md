---
title: "AVMIDIPlayer"
path: /documentation/avfaudio/avmidiplayer
url: https://developer.apple.com/documentation/avfaudio/avmidiplayer
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVMIDIPlayer

*Class*

An object that plays MIDI data through a system sound module.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVMIDIPlayer
```

## Overview

For more information about preparing your app to play audio, see [Configuring your app for media playback](../avfoundation/configuring-your-app-for-media-playback.md).

> **Important**
>
>  For more advanced MIDI playback capabilities, like playing MIDI data through an external synthesizer or sampler, use [`AVAudioEngine`](avaudioengine.md) instead.

## Topics

### Creating a MIDI player

- [`init(contentsOf:soundBankURL:)`](avmidiplayer/init(contentsof_soundbankurl_)~13f677.md) — Creates a player to play a MIDI file with the specified soundbank.
- [`init(data:soundBankURL:)`](avmidiplayer/init(data_soundbankurl_)~35c358.md) — Creates a player to play MIDI data with the specified soundbank.

### Controlling playback

- [`prepareToPlay()`](avmidiplayer/preparetoplay().md) — Prepares the player to play the sequence by prerolling all events.
- [`play(_:)`](avmidiplayer/play(__)~cda039.md) — Plays the MIDI sequence.
- [`AVMIDIPlayerCompletionHandler`](avmidiplayercompletionhandler.md) — A callback the system invokes when MIDI playback completes.
- [`stop()`](avmidiplayer/stop().md) — Stops playing the sequence.
- [`isPlaying`](avmidiplayer/isplaying.md) — A Boolean value that indicates whether the sequence is playing.

### Configuring playback settings

- [`rate`](avmidiplayer/rate.md) — The playback rate of the player.

### Accessing player timing

- [`currentPosition`](avmidiplayer/currentposition.md) — The current playback position, in seconds.
- [`duration`](avmidiplayer/duration.md) — The duration, in seconds, of the currently loaded file.

### Initializers

- [`init(contentsOfURL:soundBankURL:)`](avmidiplayer/init(contentsofurl_soundbankurl_)~52bf3b.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

### Basic playback and recording

- [`AVAudioPlayer`](avaudioplayer.md) — An object that plays audio data from a file or buffer.
- [`AVAudioRecorder`](avaudiorecorder.md) — An object that records audio data to a file.
