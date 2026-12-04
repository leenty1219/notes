---
title: "AVMusicEventEnumerationBlock"
path: /documentation/avfaudio/avmusiceventenumerationblock
url: https://developer.apple.com/documentation/avfaudio/avmusiceventenumerationblock
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMusicEventEnumerationBlock

*Type Alias*

A type you use to enumerate and remove music events, if necessary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVMusicEventEnumerationBlock = (AVMusicEvent, UnsafeMutablePointer<AVMusicTimeStamp>, UnsafeMutablePointer<ObjCBool>) -> Void
```

## Parameters

- `event`: The music event the block returns.
- `timeStamp`: The beat position of the event in the music track.
- `removeEvent`: A value that determines whether to remove the event from the track.

## Discussion

You use this type when you use [`enumerateEvents(in:using:)`](avmusictrack/enumerateevents(in_using_)~1cd828.md). If you modify `event` or `timeStamp`, you change the corresponding value in the track event.

## See Also

### Iterating over events

- [`enumerateEvents(in:using:)`](avmusictrack/enumerateevents(in_using_)~1cd828.md) — Iterates through the music events within the track.
