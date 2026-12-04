---
title: "skipToNextItem(for:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/skiptonextitem(for:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/skiptonextitem(for:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# skipToNextItem(for:)

*Instance Method*

Tells the delegate when the user requests skipping to the next item in the timeline.

**Availability:** tvOS 10.0+

```swift
optional func skipToNextItem(for playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller.

## Discussion

The framework calls this method when you set the player view controller’s skipping behavior to [`AVPlayerViewControllerSkippingBehavior.skipItem`](../avplayerviewcontrollerskippingbehavior/skipitem.md) and a user performs a forward skip gesture (by pressing the right side of the Siri Remote’s Touch surface). Implement this method to update the player view controller’s [`player`](../avplayerviewcontroller/player.md) to play the next player item.

## See Also

### Responding to navigation events

- [`playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)`](playerviewcontroller(__timetoseekafterusernavigatedfrom_to_)~af91f6.md) — Tells the delegate when the user skips, scrubs, or otherwise navigates to a new time and wants to resume playback at the target time.
- [`playerViewController(_:willResumePlaybackAfterUserNavigatedFrom:to:)`](playerviewcontroller(__willresumeplaybackafterusernavigatedfrom_to_)~da457a.md) — Tells the delegate when the user navigates to a new time and playback is about to begin.
- [`skipToPreviousItem(for:)`](skiptopreviousitem(for_)~83baf8.md) — Tells the delegate when the user requests skipping to the previous item in the timeline.
