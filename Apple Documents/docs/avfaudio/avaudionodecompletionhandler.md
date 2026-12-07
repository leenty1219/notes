---
title: "AVAudioNodeCompletionHandler"
path: /documentation/avfaudio/avaudionodecompletionhandler
url: https://developer.apple.com/documentation/avfaudio/avaudionodecompletionhandler
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioNodeCompletionHandler

*Type Alias*

A general callback handler for an audio node.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudioNodeCompletionHandler = () -> Void
```

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](avaudioplayernode/schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionCallbackType`](avaudioplayernodecompletioncallbacktype.md) — Constants that specify when the framework must invoke the completion handler.
- [`AVAudioPlayerNodeCompletionHandler`](avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
