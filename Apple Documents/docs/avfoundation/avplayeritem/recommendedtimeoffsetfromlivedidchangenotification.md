---
title: "recommendedTimeOffsetFromLiveDidChangeNotification"
path: /documentation/avfoundation/avplayeritem/recommendedtimeoffsetfromlivedidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/recommendedtimeoffsetfromlivedidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# recommendedTimeOffsetFromLiveDidChangeNotification

*Type Property*

A notification the player item posts when its offset from the live time changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class let recommendedTimeOffsetFromLiveDidChangeNotification: NSNotification.Name
```

## Discussion

Register to observe notifications of this type to observe changes to the value of the [`recommendedTimeOffsetFromLive`](recommendedtimeoffsetfromlive.md) property.

## See Also

### Observing notifications

- [`didPlayToEndTimeNotification`](didplaytoendtimenotification.md) — A notification the system posts when a player item plays to its end time.
- [`failedToPlayToEndTimeNotification`](failedtoplaytoendtimenotification.md) — A notification that the system posts when a player item fails to play to its end time.
- [`timeJumpedNotification`](timejumpednotification.md) — A notification the system posts when a player item’s time changes discontinuously.
- [`playbackStalledNotification`](playbackstallednotification.md) — A notification the system posts when a player item media doesn’t arrive in time to continue playback.
- [`mediaSelectionDidChangeNotification`](mediaselectiondidchangenotification.md) — A notification the player item posts when its media selection changes.
- [`newAccessLogEntryNotification`](newaccesslogentrynotification.md) — A notification the system posts when a player item adds a new entry to its access log.
- [`newErrorLogEntryNotification`](newerrorlogentrynotification.md) — A notification the system posts when a player item adds a new entry to its error log.
