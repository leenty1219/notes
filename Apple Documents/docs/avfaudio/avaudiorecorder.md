---
title: "AVAudioRecorder"
path: /documentation/avfaudio/avaudiorecorder
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder
kind: class
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioRecorder

*Class*

An object that records audio data to a file.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
class AVAudioRecorder
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Overview

Use an audio recorder to:

- Record audio from the system’s active input device
- Record for a specified duration or until the user stops recording
- Pause and resume a recording
- Access recording-level metering data

To record audio in iOS or tvOS, configure your audio session to use the [`record`](avaudiosession/category-swift.struct/record.md) or [`playAndRecord`](avaudiosession/category-swift.struct/playandrecord.md) category.

> **Important**
>
>  For more advanced recording capabilities, like applying signal processing to recorded audio, use [`AVAudioEngine`](avaudioengine.md) instead.

## Topics

### Creating an audio recorder

- [`init(url:settings:)`](avaudiorecorder/init(url_settings_)-5whyq~81cfa2.md) — Creates an audio recorder with settings.
- [`init(url:format:)`](avaudiorecorder/init(url_format_)-7herw~ca0664.md) — Creates an audio recorder with an audio format.

### Controlling recording

- [`prepareToRecord()`](avaudiorecorder/preparetorecord().md) — Creates an audio file and prepares the system for recording.
- [`record()`](avaudiorecorder/record().md) — Starts or resumes audio recording.
- [`record(atTime:)`](avaudiorecorder/record(attime_)~d5e621.md) — Records audio starting at a specific time.
- [`record(forDuration:)`](avaudiorecorder/record(forduration_)~251aea.md) — Records audio for the indicated duration of time.
- [`record(atTime:forDuration:)`](avaudiorecorder/record(attime_forduration_)~5fc681.md) — Records audio starting at a specific time for the indicated duration.
- [`pause()`](avaudiorecorder/pause().md) — Pauses an audio recording.
- [`stop()`](avaudiorecorder/stop().md) — Stops recording and closes the audio file.
- [`isRecording`](avaudiorecorder/isrecording.md) — A Boolean value that indicates whether the audio recorder is recording.
- [`deleteRecording()`](avaudiorecorder/deleterecording().md) — Deletes a recorded audio file.

### Accessing recorder timing

- [`currentTime`](avaudiorecorder/currenttime.md) — The time, in seconds, since the beginning of the recording.
- [`deviceCurrentTime`](avaudiorecorder/devicecurrenttime.md) — The time, in seconds, of the host audio device.

### Managing audio channels

- [`channelAssignments`](avaudiorecorder/channelassignments.md) — An array of channel descriptions associated with the audio recorder.

### Managing audio-level metering

- [`isMeteringEnabled`](avaudiorecorder/ismeteringenabled.md) — A Boolean value that indicates whether you’ve enabled the recorder to generate audio-level metering data.
- [`updateMeters()`](avaudiorecorder/updatemeters().md) — Refreshes the average and peak power values for all channels of an audio recorder.
- [`averagePower(forChannel:)`](avaudiorecorder/averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
- [`peakPower(forChannel:)`](avaudiorecorder/peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.

### Responding to recorder events

- [`delegate`](avaudiorecorder/delegate.md) — The delegate object for the audio recorder.
- [`AVAudioRecorderDelegate`](avaudiorecorderdelegate.md) — A protocol that defines the methods to respond to audio recording events and encoding errors.

### Inspecting the audio data

- [`url`](avaudiorecorder/url.md) — The URL to which the recorder writes its data.
- [`format`](avaudiorecorder/format.md) — The format of the recorded audio.
- [`settings`](avaudiorecorder/settings.md) — The settings that describe the format of the recorded audio.

### Initializers

- [`init(URL:format:)`](avaudiorecorder/init(url_format_)-hpsc~d39e69.md)
- [`init(URL:settings:)`](avaudiorecorder/init(url_settings_)-9zay9~7e175a.md)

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
- [`AVMIDIPlayer`](avmidiplayer.md) — An object that plays MIDI data through a system sound module.
