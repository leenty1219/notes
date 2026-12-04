---
title: "failedToPlayToEndTimeNotification"
path: /documentation/avfoundation/avplayeritem/failedtoplaytoendtimenotification
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/failedtoplaytoendtimenotification
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# failedToPlayToEndTimeNotification

*Type Property*

A notification that the system posts when a player item fails to play to its end time.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class let failedToPlayToEndTimeNotification: NSNotification.Name
```

## Discussion

The notification’s object is the player item that finished playing.

> **Important**
>
>  The system may post this notification on a thread other than the one you use to register the observer.

## Topics

### Error keys

- [`AVPlayerItemFailedToPlayToEndTimeErrorKey`](../avplayeritemfailedtoplaytoendtimeerrorkey.md) — The key to retrieve the error object from the notification’s user information dictionary.

## See Also

### Observing notifications

- [`didPlayToEndTimeNotification`](didplaytoendtimenotification.md) — A notification the system posts when a player item plays to its end time.
- [`timeJumpedNotification`](timejumpednotification.md) — A notification the system posts when a player item’s time changes discontinuously.
- [`playbackStalledNotification`](playbackstallednotification.md) — A notification the system posts when a player item media doesn’t arrive in time to continue playback.
- [`mediaSelectionDidChangeNotification`](mediaselectiondidchangenotification.md) — A notification the player item posts when its media selection changes.
- [`recommendedTimeOffsetFromLiveDidChangeNotification`](recommendedtimeoffsetfromlivedidchangenotification.md) — A notification the player item posts when its offset from the live time changes.
- [`newAccessLogEntryNotification`](newaccesslogentrynotification.md) — A notification the system posts when a player item adds a new entry to its access log.
- [`newErrorLogEntryNotification`](newerrorlogentrynotification.md) — A notification the system posts when a player item adds a new entry to its error log.
