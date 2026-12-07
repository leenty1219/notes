---
title: "AVPlayerViewControllerDelegate"
path: /documentation/avkit/avplayerviewcontrollerdelegate
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate
kind: protocol
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# AVPlayerViewControllerDelegate

*Protocol*

A protocol that defines the methods to implement to respond to player view controller events.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
protocol AVPlayerViewControllerDelegate : NSObjectProtocol
```

## Mentioned in

- [Adopting Picture in Picture in a standard player](adopting-picture-in-picture-in-a-standard-player.md)
- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md)
- [Working with interstitial content](working-with-interstitial-content.md)

## Topics

### Dismissing the player view controller

- [`playerViewControllerShouldDismiss(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollershoulddismiss(__)~7e6bce.md) — Asks the delegate object whether the player view controller dismisses itself upon request.
- [`playerViewControllerWillBeginDismissalTransition(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerwillbegindismissaltransition(__)~6fbcd4.md) — Tells the delegate when the player view controller is about to start its dismissal transition.
- [`playerViewControllerDidEndDismissalTransition(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerdidenddismissaltransition(__)~6ce2cd.md) — Tells the delegate when the player view controller ends its dismissal transition.

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerWillStartPictureInPicture(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerWillStopPictureInPicture(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewControllerDidStopPictureInPicture(_:)`](avplayerviewcontrollerdelegate/playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.

### Responding to navigation events

- [`playerViewController(_:timeToSeekAfterUserNavigatedFrom:to:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__timetoseekafterusernavigatedfrom_to_)~af91f6.md) — Tells the delegate when the user skips, scrubs, or otherwise navigates to a new time and wants to resume playback at the target time.
- [`playerViewController(_:willResumePlaybackAfterUserNavigatedFrom:to:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willresumeplaybackafterusernavigatedfrom_to_)~da457a.md) — Tells the delegate when the user navigates to a new time and playback is about to begin.
- [`skipToPreviousItem(for:)`](avplayerviewcontrollerdelegate/skiptopreviousitem(for_)~83baf8.md) — Tells the delegate when the user requests skipping to the previous item in the timeline.
- [`skipToNextItem(for:)`](avplayerviewcontrollerdelegate/skiptonextitem(for_)~8d02e1.md) — Tells the delegate when the user requests skipping to the next item in the timeline.

### Responding to interstitial content playback events

- [`playerViewController(_:willPresent:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willpresent_)~576ca1.md) — Tells the delegate when the player view controller is about to start playing a range of interstitial content.
- [`playerViewController(_:didPresent:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__didpresent_)~c93a59.md) — Tells the delegate when the player view controller finishes playing a range of interstitial content.

### Responding to content proposals

- [`playerViewController(_:shouldPresent:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__shouldpresent_)~8e6e03.md) — Asks the delegate whether the player view controller presents a content proposal.
- [`playerViewController(_:didAccept:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__didaccept_)~7428e2.md) — Tells the delegate when the user accepts the proposed content.
- [`playerViewController(_:didReject:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__didreject_)~4ca1c1.md) — Tells the delegate when the user rejects the proposed content.

### Responding to media selection

- [`playerViewController(_:didSelect:in:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__didselect_in_)~3fe67b.md) — Tells the delegate when the user selects a media option from a media selection group.

### Responding to transport bar changes

- [`playerViewController(_:willTransitionToVisibilityOfTransportBar:with:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willtransitiontovisibilityoftransportbar_with_)~639b06.md) — Tells the delegate when the transport bar’s visibility is about to change.
- [`AVPlayerViewControllerAnimationCoordinator`](avplayerviewcontrolleranimationcoordinator.md) — A protocol that defines the methods to implement to synchronize animations with playback controls’ visibility animation.

### Responding to channel changes

- [`playerViewController(_:skipToNextChannel:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__skiptonextchannel_)~e59e52.md) — Tells the delegate when the user wants to skip to the next channel.
- [`playerViewController(_:skipToPreviousChannel:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__skiptopreviouschannel_)~a843e0.md) — Tells the delegate when the user wants to skip to the previous channel.
- [`nextChannelInterstitialViewController(for:)`](avplayerviewcontrollerdelegate/nextchannelinterstitialviewcontroller(for_)~19577a.md) — Asks the delegate for a view controller that describes the layout of the next channel’s interstitial view.
- [`previousChannelInterstitialViewController(for:)`](avplayerviewcontrollerdelegate/previouschannelinterstitialviewcontroller(for_)~9a6076.md) — Asks the delegate for a view controller that describes the layout of the previous channel’s interstitial view.

### Responding to full-screen presentations

- [`playerViewController(_:willBeginFullScreenPresentationWithAnimationCoordinator:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willbeginfullscreenpresentationwithanimationcoordinator_)~9bd389.md) — Tells the delegate when the player view controller is about to start full-screen display.
- [`playerViewController(_:willEndFullScreenPresentationWithAnimationCoordinator:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__willendfullscreenpresentationwithanimationcoordinator_)~ad0d73.md) — Tells the delegate when the player view controller is about to end full-screen display.
- [`playerViewController(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)`](avplayerviewcontrollerdelegate/playerviewcontroller(__restoreuserinterfaceforfullscreenexitwithcompletionhandler_)~18576f.md) — Tells the delegate to restore the app’s user interface after returning from a full-screen presentation.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Standard player interfaces

- [Playing video content in a standard user interface](playing-video-content-in-a-standard-user-interface.md) — Play media full screen, embedded inline, or in a floating Picture in Picture (PiP) window using a player view controller.
- [Customizing the tvOS playback experience](customizing-the-tvos-playback-experience.md) — Adopt the latest features of the redesigned tvOS player user interface to provide a more streamlined way to watch your content.
- [Adopting the system player interface in visionOS](adopting-the-system-player-interface-in-visionos.md) — Provide an optimized viewing experience for watching 3D video content.
- [`AVPlayerViewController`](avplayerviewcontroller.md) — A view controller that displays content from a player and presents a native user interface to control playback.
- [`AVPlayerView`](avplayerview.md) — A view that displays content from a player and presents a native user interface to control playback.
- [`AVPlayerViewDelegate`](avplayerviewdelegate.md) — A protocol that defines the methods to implement to participate in the player view’s full-screen presentation life cycle.
- [`VideoPlayer`](videoplayer.md) — A view that displays content from a player and a native user interface to control playback.
