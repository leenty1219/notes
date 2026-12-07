---
title: "timeJumpedNotification"
path: /documentation/avfoundation/avplayeritem/timejumpednotification
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/timejumpednotification
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# timeJumpedNotification

*Type Property*

A notification the system posts when a player item’s time changes discontinuously.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class let timeJumpedNotification: NSNotification.Name
```

## Discussion

The notification’s object is the player item.

> **Important**
>
>  The system may post this notification on a thread other than the one you use to register the observer.

## Topics

### User information keys

- [`timeJumpedOriginatingParticipantKey`](timejumpedoriginatingparticipantkey.md) — A key to retrieve a unique identifier of the participant that caused the time jump.

## See Also

### Observing notifications

- [`didPlayToEndTimeNotification`](didplaytoendtimenotification.md) — A notification the system posts when a player item plays to its end time.
- [`failedToPlayToEndTimeNotification`](failedtoplaytoendtimenotification.md) — A notification that the system posts when a player item fails to play to its end time.
- [`playbackStalledNotification`](playbackstallednotification.md) — A notification the system posts when a player item media doesn’t arrive in time to continue playback.
- [`mediaSelectionDidChangeNotification`](mediaselectiondidchangenotification.md) — A notification the player item posts when its media selection changes.
- [`recommendedTimeOffsetFromLiveDidChangeNotification`](recommendedtimeoffsetfromlivedidchangenotification.md) — A notification the player item posts when its offset from the live time changes.
- [`newAccessLogEntryNotification`](newaccesslogentrynotification.md) — A notification the system posts when a player item adds a new entry to its access log.
- [`newErrorLogEntryNotification`](newerrorlogentrynotification.md) — A notification the system posts when a player item adds a new entry to its error log.
