---
title: "playerViewController(_:willResumePlaybackAfterUserNavigatedFrom:to:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willresumeplaybackafterusernavigatedfrom:to:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willresumeplaybackafterusernavigatedfrom:to:)
kind: method
module: AVKit
platforms: "tvOS 9.0+"
---

# playerViewController(_:willResumePlaybackAfterUserNavigatedFrom:to:)

*Instance Method*

Tells the delegate when the user navigates to a new time and playback is about to begin.

**Availability:** tvOS 9.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, willResumePlaybackAfterUserNavigatedFrom oldTime: CMTime, to targetTime: CMTime)
```

## Parameters

- `playerViewController`: The player view controller.
- `oldTime`: The current playback time before the user began navigating.
- `targetTime`: The new time where playback is about to resume.

## Discussion

Unlike the [`timeJumpedNotification`](../../avfoundation/avplayeritem/timejumpednotification.md) notification, this method fires only for complete, user-initiated navigation events. For example, if the user begins scrubbing through the media timeline and pauses several times before resuming playback, the player view controller calls this method only once.

You can use this method to present interstitial content before resuming playback, however, it’s recommended to use [`playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)`](playerviewcontroller(__timetoseekafterusernavigatedfrom_to_)~af91f6.md) for this purpose.

## See Also

### Responding to navigation events

- [`playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)`](playerviewcontroller(__timetoseekafterusernavigatedfrom_to_)~af91f6.md) — Tells the delegate when the user skips, scrubs, or otherwise navigates to a new time and wants to resume playback at the target time.
- [`skipToPreviousItem(for:)`](skiptopreviousitem(for_)~83baf8.md) — Tells the delegate when the user requests skipping to the previous item in the timeline.
- [`skipToNextItem(for:)`](skiptonextitem(for_)~8d02e1.md) — Tells the delegate when the user requests skipping to the next item in the timeline.
