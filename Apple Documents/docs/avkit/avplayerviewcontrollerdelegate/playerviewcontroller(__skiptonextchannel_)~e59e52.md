---
title: "playerViewController(_:skipToNextChannel:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:skiptonextchannel:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:skiptonextchannel:)
kind: method
module: AVKit
platforms: "tvOS 13.0+"
---

# playerViewController(_:skipToNextChannel:)

*Instance Method*

Tells the delegate when the user wants to skip to the next channel.

**Availability:** tvOS 13.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, skipToNextChannel completion: @escaping @Sendable (Bool) -> Void)
```
*Platforms: tvOS*

```swift
optional func playerViewControllerSkipToNextChannel(_ playerViewController: AVPlayerViewController) async -> Bool
```
*Platforms: tvOS*

## Parameters

- `playerViewController`: The player view controller.
- `completion`: A completion callback to invoke to dismiss the channel’s interstitial view.

## Discussion

To enable channel skipping, adopt this method and replace the current player item with one that reflects the next channel’s content, and call the completion handler to dismiss the channel’s interstitial view. Each call to this method should advance one channel, relative to the previous request, even if the prior request hasn’t yet completed.

> **Important**
>
>  Only live video streams support channel skipping. This feature isn’t supported for VOD streams or local media.

## See Also

### Responding to channel changes

- [`playerViewController(_:skipToPreviousChannel:)`](playerviewcontroller(__skiptopreviouschannel_)~a843e0.md) — Tells the delegate when the user wants to skip to the previous channel.
- [`nextChannelInterstitialViewController(for:)`](nextchannelinterstitialviewcontroller(for_)~19577a.md) — Asks the delegate for a view controller that describes the layout of the next channel’s interstitial view.
- [`previousChannelInterstitialViewController(for:)`](previouschannelinterstitialviewcontroller(for_)~9a6076.md) — Asks the delegate for a view controller that describes the layout of the previous channel’s interstitial view.
