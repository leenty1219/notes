---
title: "AVAudioPlayerNode"
path: /documentation/avfaudio/avaudioplayernode
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioPlayerNode

*Class*

An object for scheduling the playback of buffers or segments of audio files.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioPlayerNode
```

## Overview

This audio node supports scheduling the playback of [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) instances, or segments of audio files that you open through [`AVAudioFile`](avaudiofile.md). You can schedule buffers and segments to play at specific points in time or to play immediately following preceding segments.

Generally, you want to configure the node’s output format with the same number of channels as in the files and buffers. Otherwise, the node drops or adds channels as necessary. It’s usually preferable to use an [`AVAudioMixerNode`](avaudiomixernode.md) for this configuration.

Similarly, when playing file segments, the node makes sample rate conversions, if necessary. It’s preferable to configure the node’s output sample rate to match that of the files, and to use a mixer to perform the rate conversion.

When playing buffers, there’s an implicit assumption that the buffers are at the same sample rate as the node’s output format.

The [`stop()`](avaudioplayernode/stop().md) method unschedules all previously scheduled buffers and file segments, and returns the player timeline to sample time `0`.

> **Note**
>
>  The `AVAudioPlayerNode` class isn’t key-value observing compliant, and may indicate that Combine publishers are available. Don’t use them for monitoring changes.

### Player timeline

The usual [`AVAudioNode`](avaudionode.md) sample times, which [`lastRenderTime`](avaudionode/lastrendertime.md) observes, have an arbitrary zero point. The `AVAudioPlayerNode` class superimposes a second player timeline on top of this to reflect when the player starts and intervals when it pauses. The methods [`nodeTime(forPlayerTime:)`](avaudioplayernode/nodetime(forplayertime_)~546785.md) and [`playerTime(forNodeTime:)`](avaudioplayernode/playertime(fornodetime_)~077db9.md) convert between the two.

### Scheduling playback time

The [`scheduleBuffer(_:at:options:completionHandler:)`](avaudioplayernode/schedulebuffer(__at_options_completionhandler_)~776528.md), [`scheduleFile(_:at:completionHandler:)`](avaudioplayernode/schedulefile(__at_completionhandler_)~623ff5.md), and [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) methods take an [`AVAudioTime`](avaudiotime.md) `when` parameter, and you interpret it as follows:

- If the `when` parameter is `nil`:
- If there are previous commands, the new one plays immediately following the last one.
- Otherwise, if the node is in a playing state, the event plays in the very near future.
- Otherwise, the command plays at sample time `0`.
- If the `when` parameter is a sample time, the parameter interprets it as such.
- If the `when` parameter is a host time, the system ignores it unless the sample time is invalid when the engine is rendering to an audio device.

The scheduling methods fail if:

- A buffer’s channel count doesn’t match that of the node’s output format.
- The system can’t access a file.
- An [`AVAudioTime`](avaudiotime.md) doesn’t specify a valid sample time or a host time.
- A segment’s start frame or frame count is a negative value.

### Handling buffer or file completion

The buffer of file completion handlers are a means to schedule more data if available on the player node. For more information on the different completion callback types, see [`AVAudioPlayerNodeCompletionCallbackType`](avaudioplayernodecompletioncallbacktype.md).

> **Important**
>
>  Don’t stop a player within a completion handler callback because it can deadlock while trying to unschedule already scheduled buffers.

### Rendering offline

When you use a player node with the engine operating in manual rendering mode, you use the buffer or file completion handlers — [`lastRenderTime`](avaudionode/lastrendertime.md), [`latency`](avaudionode/latency.md), and [`outputPresentationLatency`](avaudionode/outputpresentationlatency.md) — to track how much data the player rendered and how much remains to render.

## Topics

### Creating a player node

- [`init()`](avaudioplayernode/init().md) — Creates an initialized audio player node.

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](avaudioplayernode/schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionCallbackType`](avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioPlayerNodeCompletionHandler`](avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
- [`AVAudioNodeCompletionHandler`](avaudionodecompletionhandler.md) — A general callback handler for an audio node.

### Scheduling buffers

- [`scheduleBuffer(_:at:options:completionHandler:)`](avaudioplayernode/schedulebuffer(__at_options_completionhandler_)~776528.md) — Schedules the playing samples from an audio buffer at the time and playback options you specify.
- [`scheduleBuffer(_:completionHandler:)`](avaudioplayernode/schedulebuffer(__completionhandler_)~f0de75.md) — Schedules the playing samples from an audio buffer.
- [`scheduleBuffer(_:at:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__at_options_completioncallbacktype_completionhandler_)~6bfe0f.md) — Schedules the playing samples from an audio buffer with the playback options you specify.
- [`scheduleBuffer(_:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__completioncallbacktype_completionhandler_)~919b5b.md) — Schedules the playing samples from an audio buffer with the callback option you specify.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-3ewd3~16e2c8.md) — Schedules playing samples from an audio buffer.
- [`scheduleBuffer(_:atTime:options:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulebuffer(__attime_options_completioncallbacktype_completionhandler_)-81qje~2a17c8.md) — Schedules playing samples from a read-only audio buffer.
- [`AVAudioPlayerNodeBufferOptions`](avaudioplayernodebufferoptions.md) — The buffer options that control the playback scheduling.

### Converting node and player times

- [`nodeTime(forPlayerTime:)`](avaudioplayernode/nodetime(forplayertime_)~546785.md) — Converts from player time to node time.
- [`playerTime(forNodeTime:)`](avaudioplayernode/playertime(fornodetime_)~077db9.md) — Converts from node time to player time.

### Controlling playback

- [`prepare(withFrameCount:)`](avaudioplayernode/prepare(withframecount_)~167f5f.md) — Prepares the file regions or buffers you schedule for playback.
- [`playAudio()`](avaudioplayernode/playaudio().md)
- [`playAudio(at:)`](avaudioplayernode/playaudio(at_)~a9a74e.md)
- [`play()`](avaudioplayernode/play().md) — Starts or resumes playback immediately. *(deprecated)*
- [`play(at:)`](avaudioplayernode/play(at_)~73e31b.md) — Starts or resumes playback at a time you specify. *(deprecated)*
- [`isPlaying`](avaudioplayernode/isplaying.md) — A Boolean value that indicates whether the player is playing.
- [`pause()`](avaudioplayernode/pause().md) — Pauses the node’s playback.
- [`stop()`](avaudioplayernode/stop().md) — Clears all of the node’s events you schedule and stops playback.

## Relationships

### Inherits From

- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

### Conforms To

- [`AVAudio3DMixing`](avaudio3dmixing.md) — A collection of properties that define 3D mixing properties.
- [`AVAudioMixing`](avaudiomixing.md) — A collection of properties that are applicable to the input bus of a mixer node.
- [`AVAudioStereoMixing`](avaudiostereomixing.md) — A protocol that defines stereo mixing properties a mixer uses.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduled playback

- [Building an audio sequencer to arrange and play clips](building-an-audio-sequencer-to-arrange-and-play-clips.md) — Synchronize audio loops with a main tempo by creating a real-time clip launcher.
- [Playing custom audio with your own player](playing-custom-audio-with-your-own-player.md) — Construct an audio player to play your custom audio data, and optionally take advantage of the advanced features of AirPlay 2.
