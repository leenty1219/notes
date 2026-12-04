---
title: "playerViewController(_:shouldPresent:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:shouldpresent:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:shouldpresent:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# playerViewController(_:shouldPresent:)

*Instance Method*

Asks the delegate whether the player view controller presents a content proposal.

**Availability:** tvOS 10.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, shouldPresent proposal: AVContentProposal) -> Bool
```

## Parameters

- `playerViewController`: The player view controller.
- `proposal`: The content proposal to present.

## Return Value

`true` if the player view controller should propose the content; otherwise `false`.

## Mentioned in

- [Presenting content proposals in tvOS](../presenting-content-proposals-in-tvos.md)

## See Also

### Responding to content proposals

- [`playerViewController(_:didAccept:)`](playerviewcontroller(__didaccept_)~7428e2.md) — Tells the delegate when the user accepts the proposed content.
- [`playerViewController(_:didReject:)`](playerviewcontroller(__didreject_)~4ca1c1.md) — Tells the delegate when the user rejects the proposed content.
