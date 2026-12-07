---
title: "previousChannelInterstitialViewController(for:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/previouschannelinterstitialviewcontroller(for:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/previouschannelinterstitialviewcontroller(for:)
kind: method
module: AVKit
platforms: "tvOS 13.0+"
---

# previousChannelInterstitialViewController(for:)

*Instance Method*

Asks the delegate for a view controller that describes the layout of the previous channel’s interstitial view.

**Availability:** tvOS 13.0+

```swift
optional func previousChannelInterstitialViewController(for playerViewController: AVPlayerViewController) -> UIViewController
```

## Parameters

- `playerViewController`: The player view controller.

## Discussion

The framework calls this method when the user initiates, but hasn’t yet committed, a change in channel. The framework may call this method while a previous channel’s interstitial view is visible (on screen, or transitioning).

> **Important**
>
>  Only live video streams support channel skipping. This feature isn’t supported for VOD streams or local media.

## See Also

### Responding to channel changes

- [`playerViewController(_:skipToNextChannel:)`](playerviewcontroller(__skiptonextchannel_)~e59e52.md) — Tells the delegate when the user wants to skip to the next channel.
- [`playerViewController(_:skipToPreviousChannel:)`](playerviewcontroller(__skiptopreviouschannel_)~a843e0.md) — Tells the delegate when the user wants to skip to the previous channel.
- [`nextChannelInterstitialViewController(for:)`](nextchannelinterstitialviewcontroller(for_)~19577a.md) — Asks the delegate for a view controller that describes the layout of the next channel’s interstitial view.
