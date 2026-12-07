---
title: "playerViewController(_:skipToPreviousChannel:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:skiptopreviouschannel:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:skiptopreviouschannel:)
kind: method
module: AVKit
platforms: "tvOS 13.0+"
---

# playerViewController(_:skipToPreviousChannel:)

*Instance Method*

Tells the delegate when the user wants to skip to the previous channel.

**Availability:** tvOS 13.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, skipToPreviousChannel completion: @escaping @Sendable (Bool) -> Void)
```
*Platforms: tvOS*

```swift
optional func playerViewControllerSkipToPreviousChannel(_ playerViewController: AVPlayerViewController) async -> Bool
```
*Platforms: tvOS*

## Parameters

- `playerViewController`: The player view controller.
- `completion`: A completion callback to invoke to dismiss the channel’s interstitial view.

## Discussion

Each call to this method should advance one channel, relative to the previous request, even if the prior request hasn’t yet completed. Adopt this method and replace the current player item with one that reflects the previous channel’s content, and call the completion block to dismiss the channel’s interstitial view.

> **Important**
>
>  Only live video streams support channel skipping. This feature isn’t supported for VOD streams or local media.

## See Also

### Responding to channel changes

- [`playerViewController(_:skipToNextChannel:)`](playerviewcontroller(__skiptonextchannel_)~e59e52.md) — Tells the delegate when the user wants to skip to the next channel.
- [`nextChannelInterstitialViewController(for:)`](nextchannelinterstitialviewcontroller(for_)~19577a.md) — Asks the delegate for a view controller that describes the layout of the next channel’s interstitial view.
- [`previousChannelInterstitialViewController(for:)`](previouschannelinterstitialviewcontroller(for_)~9a6076.md) — Asks the delegate for a view controller that describes the layout of the previous channel’s interstitial view.
