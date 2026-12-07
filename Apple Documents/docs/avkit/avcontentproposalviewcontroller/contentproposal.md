---
title: "contentProposal"
path: /documentation/avkit/avcontentproposalviewcontroller/contentproposal
url: https://developer.apple.com/documentation/avkit/avcontentproposalviewcontroller/contentproposal
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# contentProposal

*Instance Property*

A prosal of content to play.

**Availability:** tvOS 10.0+

```swift
var contentProposal: AVContentProposal? { get }
```

## Discussion

The associated player view controller sets this property value.

## See Also

### Configuring the proposal

- [`AVContentProposal`](../avcontentproposal.md) — An object that describes the content to propose playing after the current item finishes.
- [`dateOfAutomaticAcceptance`](dateofautomaticacceptance.md) — The date that the system automatically accepts a proposal if the user doesn’t intervene.
- [`playerLayoutGuide`](playerlayoutguide.md) — A layout guide that tracks the size and location of the player view.
- [`preferredPlayerViewFrame`](preferredplayerviewframe.md) — The preferred presentation frame of the player view while the content proposal is active.
