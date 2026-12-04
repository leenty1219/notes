---
title: "scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)"
path: /documentation/avfaudio/avaudioplayernode/schedulesegment(_:startingframe:framecount:at:completioncallbacktype:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/schedulesegment(_:startingframe:framecount:at:completioncallbacktype:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)

*Instance Method*

Schedules the playing of an audio file segment with a callback option you specify.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func scheduleSegment(_ file: AVAudioFile, startingFrame startFrame: AVAudioFramePosition, frameCount numberFrames: AVAudioFrameCount, at when: AVAudioTime?, completionCallbackType callbackType: AVAudioPlayerNodeCompletionCallbackType, completionHandler: (@Sendable (AVAudioPlayerNodeCompletionCallbackType) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func scheduleSegment(_ file: AVAudioFile, startingFrame startFrame: AVAudioFramePosition, frameCount numberFrames: AVAudioFrameCount, at when: AVAudioTime?, completionCallbackType callbackType: AVAudioPlayerNodeCompletionCallbackType) async -> AVAudioPlayerNodeCompletionCallbackType
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `file`: The file to play.
- `startFrame`: The starting frame position in the stream.
- `numberFrames`: The number of frames to play.
- `when`: The time the region plays.
- `callbackType`: The option to specify when the system must call the completion handler.
- `completionHandler`: The handler the system calls after the player schedules the segment for playback on the render thread, or the player stops.

## Discussion

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`AVAudioPlayerNodeCompletionCallbackType`](../avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioPlayerNodeCompletionHandler`](../avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
- [`AVAudioNodeCompletionHandler`](../avaudionodecompletionhandler.md) — A general callback handler for an audio node.
