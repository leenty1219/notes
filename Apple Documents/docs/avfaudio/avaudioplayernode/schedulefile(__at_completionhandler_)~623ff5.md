---
title: "scheduleFile(_:at:completionHandler:)"
path: /documentation/avfaudio/avaudioplayernode/schedulefile(_:at:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernode/schedulefile(_:at:completionhandler:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# scheduleFile(_:at:completionHandler:)

*Instance Method*

Schedules the playing of an entire audio file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func scheduleFile(_ file: AVAudioFile, at when: AVAudioTime?, completionHandler: (@Sendable () -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func scheduleFile(_ file: AVAudioFile, at when: AVAudioTime?) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `file`: The URL of the file to play.
- `when`: The time the buffer plays. For more information, see [Scheduling playback time](../avaudioplayernode.md#Scheduling-playback-time).
- `completionHandler`: The handler the system calls after the player schedules the file for playback on the render thread, or the player stops.

## Discussion

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionCallbackType`](../avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioPlayerNodeCompletionHandler`](../avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
- [`AVAudioNodeCompletionHandler`](../avaudionodecompletionhandler.md) — A general callback handler for an audio node.
