---
title: "playerViewController(_:didReject:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didreject:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:didreject:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# playerViewController(_:didReject:)

*Instance Method*

Tells the delegate when the user rejects the proposed content.

**Availability:** tvOS 10.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, didReject proposal: AVContentProposal)
```

## Parameters

- `playerViewController`: The player view controller.
- `proposal`: The content proposal.

## Mentioned in

- [Presenting content proposals in tvOS](../presenting-content-proposals-in-tvos.md)

## See Also

### Responding to content proposals

- [`playerViewController(_:shouldPresent:)`](playerviewcontroller(__shouldpresent_)~8e6e03.md) — Asks the delegate whether the player view controller presents a content proposal.
- [`playerViewController(_:didAccept:)`](playerviewcontroller(__didaccept_)~7428e2.md) — Tells the delegate when the user accepts the proposed content.
