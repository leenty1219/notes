---
title: "AVAudioPlayerNodeCompletionCallbackType"
path: /documentation/avfaudio/avaudioplayernodecompletioncallbacktype
url: https://developer.apple.com/documentation/avfaudio/avaudioplayernodecompletioncallbacktype
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioPlayerNodeCompletionCallbackType

*Enumeration*

Constants that specify when the framework must invoke the completion handler.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum AVAudioPlayerNodeCompletionCallbackType
```

## Topics

### Creating a callback type

- [`init(rawValue:)`](avaudioplayernodecompletioncallbacktype/init(rawvalue_)~856649.md)

### Choosing a callback type

- [`AVAudioPlayerNodeCompletionCallbackType.dataConsumed`](avaudioplayernodecompletioncallbacktype/dataconsumed.md) — A completion handler that indicates the player consumes the buffer or file data.
- [`AVAudioPlayerNodeCompletionCallbackType.dataRendered`](avaudioplayernodecompletioncallbacktype/datarendered.md) — A completion handler that indicates the player renders the buffer or file data.
- [`AVAudioPlayerNodeCompletionCallbackType.dataPlayedBack`](avaudioplayernodecompletioncallbacktype/dataplayedback.md) — A completion handler that indicates the player finishes the buffer or file data.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduling files and segments

- [`scheduleFile(_:at:completionHandler:)`](avaudioplayernode/schedulefile(__at_completionhandler_)~623ff5.md) — Schedules the playing of an entire audio file.
- [`scheduleFile(_:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulefile(__at_completioncallbacktype_completionhandler_)~32b052.md) — Schedules the playing of an entire audio file with a callback option you specify.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completionhandler_)~179ae2.md) — Schedules the playing of an audio file segment.
- [`scheduleSegment(_:startingFrame:frameCount:at:completionCallbackType:completionHandler:)`](avaudioplayernode/schedulesegment(__startingframe_framecount_at_completioncallbacktype_completionhandler_)~7dbcc0.md) — Schedules the playing of an audio file segment with a callback option you specify.
- [`AVAudioPlayerNodeCompletionHandler`](avaudioplayernodecompletionhandler.md) — The callback handler for buffer or file completion.
- [`AVAudioNodeCompletionHandler`](avaudionodecompletionhandler.md) — A general callback handler for an audio node.
