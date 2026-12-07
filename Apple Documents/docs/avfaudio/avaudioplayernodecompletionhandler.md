---
title: "AVAudioPlayerNodeCompletionHandler"
path: /documentation/avfaudio/avaudioplayernodecompletionhandler
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernodecompletionhandler
kind: typealias
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVAudioPlayerNodeCompletionHandler

*Type Alias*

The callback handler for buffer or file completion.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
typealias AVAudioPlayerNodeCompletionHandler = (AVAudioPlayerNodeCompletionCallbackType) -> Void
```

## Parameters

- `callbackType`: The option to specify when the system must call the completion handler.

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](avaudioplayernode/schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionCallbackType`](avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioNodeCompletionHandler`](avaudionodecompletionhandler.md) — A general callback handler for an audio node.
