---
title: "scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)"
path: /documentation/avfaudio/avaudioplayernode/schedulesegment(_:startingframe:framecount:at:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/schedulesegment(_:startingframe:framecount:at:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)

*Instance Method*

Schedules the playing of an audio file segment.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func scheduleSegment(_ file: AVAudioFile, startingFrame startFrame: AVAudioFramePosition, frameCount numberFrames: AVAudioFrameCount, at when: AVAudioTime?, completionHandler: (@Sendable () -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func scheduleSegment(_ file: AVAudioFile, startingFrame startFrame: AVAudioFramePosition, frameCount numberFrames: AVAudioFrameCount, at when: AVAudioTime?) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `file`: The URL of the file to play.
- `startFrame`: The starting frame position in the stream.
- `numberFrames`: The number of frames to play.
- `when`: The time the buffer plays. For more information, see [Scheduling playback time](../avaudioplayernode.md#Scheduling-playback-time).
- `completionHandler`: The handler the system calls after the player schedules the segment for playback on the render thread, or the player stops.

## Discussion

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionCallbackType`](../avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioPlayerNodeCompletionHandler`](../avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
- [`AVAudioNodeCompletionHandler`](../avaudionodecompletionhandler.md) — A general callback handler for an audio node.
