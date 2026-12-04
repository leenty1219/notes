---
title: "dateOfAutomaticAcceptance"
path: /documentation/avkit/avcontentproposalviewcontroller/dateofautomaticacceptance
url: https://developer.apple.com/documentation/avkit/avcontentproposalviewcontroller/dateofautomaticacceptance
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# dateOfAutomaticAcceptance

*Instance Property*

The date that the system automatically accepts a proposal if the user doesn’t intervene.

**Availability:** tvOS 10.0+

```swift
var dateOfAutomaticAcceptance: Date? { get set }
```

## Discussion

The system schedules the proposal when you present it, and may unschedule it if the user cancels automatic acceptance, manually accepts, or otherwise dismisses the proposal.

Set this property to `nil` to cancel automatic acceptance.

## See Also

### Configuring the proposal

- [`contentProposal`](contentproposal.md) — A prosal of content to play.
- [`AVContentProposal`](../avcontentproposal.md) — An object that describes the content to propose playing after the current item finishes.
- [`playerLayoutGuide`](playerlayoutguide.md) — A layout guide that tracks the size and location of the player view.
- [`preferredPlayerViewFrame`](preferredplayerviewframe.md) — The preferred presentation frame of the player view while the content proposal is active.
