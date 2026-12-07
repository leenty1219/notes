---
title: "AVAudioPlayer"
path: /documentation/avfaudio/avaudioplayer
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer
kind: class
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AVAudioPlayer

*Class*

An object that plays audio data from a file or buffer.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
class AVAudioPlayer
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Overview

Use an audio player to:

- Play audio of any duration from a file or buffer
- Control the volume, panning, rate, and looping behavior of the played audio
- Access playback-level metering data
- Play multiple sounds simultaneously by synchronizing the playback of multiple players

For more information about preparing your app to play audio, see [Configuring your app for media playback](../avfoundation/configuring-your-app-for-media-playback.md).

> **Important**
>
>  For more advanced playback capabilities, like playing streaming or positional audio, use [`AVAudioEngine`](avaudioengine.md) instead.

## Topics

### Creating an audio player

- [`init(contentsOf:)`](avaudioplayer/init(contentsof_)~d53f41.md) — Creates a player to play audio from a file.
- [`init(contentsOf:fileTypeHint:)`](avaudioplayer/init(contentsof_filetypehint_)~e1937f.md) — Creates a player to play audio from a file of a particular type.
- [`init(data:)`](avaudioplayer/init(data_)~bd64cf.md) — Creates a player to play in-memory audio data.
- [`init(data:fileTypeHint:)`](avaudioplayer/init(data_filetypehint_)~a77770.md) — Creates a player to play in-memory audio data of a particular type.

### Controlling playback

- [`prepareToPlay()`](avaudioplayer/preparetoplay().md) — Prepares the player for audio playback.
- [`play()`](avaudioplayer/play().md) — Plays audio asynchronously.
- [`play(atTime:)`](avaudioplayer/play(attime_)~2d696c.md) — Plays audio asynchronously, starting at a specified point in the audio output device’s timeline.
- [`pause()`](avaudioplayer/pause().md) — Pauses audio playback.
- [`stop()`](avaudioplayer/stop().md) — Stops playback and undoes the setup the system requires for playback.
- [`isPlaying`](avaudioplayer/isplaying.md) — A Boolean value that indicates whether the player is currently playing audio.

### Configuring playback settings

- [`volume`](avaudioplayer/volume.md) — The audio player’s volume relative to other audio output.
- [`setVolume(_:fadeDuration:)`](avaudioplayer/setvolume(__fadeduration_)~40e976.md) — Changes the audio player’s volume over a duration of time.
- [`pan`](avaudioplayer/pan.md) — The audio player’s stereo pan position.
- [`enableRate`](avaudioplayer/enablerate.md) — A Boolean value that indicates whether you can adjust the playback rate of the audio player.
- [`rate`](avaudioplayer/rate.md) — The audio player’s playback rate.
- [`numberOfLoops`](avaudioplayer/numberofloops.md) — The number of times the audio repeats playback.

### Accessing player timing

- [`currentTime`](avaudioplayer/currenttime.md) — The current playback time, in seconds, within the audio timeline.
- [`duration`](avaudioplayer/duration.md) — The total duration, in seconds, of the player’s audio.

### Configuring the Spatial Audio experience

- [`intendedSpatialExperience`](avaudioplayer/intendedspatialexperience-27klj.md) — The intended spatial experience for this player.

### Managing audio channels

- [`numberOfChannels`](avaudioplayer/numberofchannels.md) — The number of audio channels in the player’s audio.
- [`channelAssignments`](avaudioplayer/channelassignments.md) — An array of channel descriptions for the audio player.

### Managing audio-level metering

- [`isMeteringEnabled`](avaudioplayer/ismeteringenabled.md) — A Boolean value that indicates whether the player is able to generate audio-level metering data.
- [`updateMeters()`](avaudioplayer/updatemeters().md) — Refreshes the average and peak power values for all channels of an audio player.
- [`averagePower(forChannel:)`](avaudioplayer/averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
- [`peakPower(forChannel:)`](avaudioplayer/peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.

### Responding to player events

- [`delegate`](avaudioplayer/delegate.md) — The delegate object for the audio player.
- [`AVAudioPlayerDelegate`](avaudioplayerdelegate.md) — A protocol that defines the methods to respond to audio playback events and decoding errors.

### Inspecting the audio data

- [`url`](avaudioplayer/url.md) — The URL of the audio file.
- [`data`](avaudioplayer/data.md) — The audio data associated with the player.
- [`format`](avaudioplayer/format.md) — The format of the player’s audio data.
- [`settings`](avaudioplayer/settings.md) — A dictionary that provides information about the player’s audio data.

### Accessing device information

- [`currentDevice`](avaudioplayer/currentdevice.md) — The unique identifier of the current audio player.
- [`deviceCurrentTime`](avaudioplayer/devicecurrenttime.md) — The time value, in seconds, of the audio output device’s clock.

### Initializers

- [`init(contentsOfURL:)`](avaudioplayer/init(contentsofurl_)~9663fe.md)
- [`init(contentsOfURL:fileTypeHint:)`](avaudioplayer/init(contentsofurl_filetypehint_)~1797bc.md)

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

- [`AVAudioRecorder`](avaudiorecorder.md) — An object that records audio data to a file.
- [`AVMIDIPlayer`](avmidiplayer.md) — An object that plays MIDI data through a system sound module.
