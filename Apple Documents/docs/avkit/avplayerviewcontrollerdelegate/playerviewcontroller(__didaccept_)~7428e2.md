---
title: "playerViewController(_:didAccept:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didaccept:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didaccept:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# playerViewController(_:didAccept:)

*Instance Method*

Tells the delegate when the user accepts the proposed content.

**Availability:** tvOS 10.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, didAccept proposal: AVContentProposal)
```

## Parameters

- `playerViewController`: The player view controller.
- `proposal`: The content proposal.

## Mentioned in

- [Presenting content proposals in tvOS](../presenting-content-proposals-in-tvos.md)

## Discussion

Implement this method to replace the player’s current player item with a player item for the proposed content.

## See Also

### Responding to content proposals

- [`playerViewController(_:shouldPresent:)`](playerviewcontroller(__shouldpresent_)~8e6e03.md) — Asks the delegate whether the player view controller presents a content proposal.
- [`playerViewController(_:didReject:)`](playerviewcontroller(__didreject_)~4ca1c1.md) — Tells the delegate when the user rejects the proposed content.
