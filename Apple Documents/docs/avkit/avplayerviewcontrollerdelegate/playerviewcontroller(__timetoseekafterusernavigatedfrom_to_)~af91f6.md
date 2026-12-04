---
title: "playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:timetoseekafterusernavigatedfrom:to:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:timetoseekafterusernavigatedfrom:to:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)

*Instance Method*

Tells the delegate when the user skips, scrubs, or otherwise navigates to a new time and wants to resume playback at the target time.

**Availability:** tvOS 10.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, timeToSeekAfterUserNavigatedFrom oldTime: CMTime, to targetTime: CMTime) -> CMTime
```

## Parameters

- `playerViewController`: The player view controller.
- `oldTime`: The current playback time before the user began navigating.
- `targetTime`: The time to which the user navigated.

## Return Value

The time at which to begin playback.

## Mentioned in

- [Working with interstitial content](../working-with-interstitial-content.md)

## Discussion

The framework calls this method prior to beginning playback after a user-initiated scrubbing request. You can return a time value other than the specified target time if needed to enforce certain business rules. For instance, you may want to return a different time to prevent users from skipping past ad breaks in your program.

## See Also

### Responding to navigation events

- [`playerViewController(_:willResumePlaybackAfterUserNavigatedFrom:to:)`](playerviewcontroller(__willresumeplaybackafterusernavigatedfrom_to_)~da457a.md) — Tells the delegate when the user navigates to a new time and playback is about to begin.
- [`skipToPreviousItem(for:)`](skiptopreviousitem(for_)~83baf8.md) — Tells the delegate when the user requests skipping to the previous item in the timeline.
- [`skipToNextItem(for:)`](skiptonextitem(for_)~8d02e1.md) — Tells the delegate when the user requests skipping to the next item in the timeline.
