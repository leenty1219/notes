---
title: "dismissContentProposal(for:animated:completion:)"
path: /documentation/avkit/avcontentproposalviewcontroller/dismisscontentproposal(for:animated:completion:)
url: https://developer.apple.com/documentation/avkit/avcontentproposalviewcontroller/dismisscontentproposal(for:animated:completion:)
kind: method
module: AVKit
platforms: "tvOS 10.0+"
---

# dismissContentProposal(for:animated:completion:)

*Instance Method*

Dismisses the current content proposal.

**Availability:** tvOS 10.0+

```swift
func dismissContentProposal(for action: AVContentProposalAction, animated: Bool, completion block: (() -> Void)? = nil)
```
*Platforms: tvOS*

```swift
func dismissContentProposal(for action: AVContentProposalAction, animated: Bool) async
```
*Platforms: tvOS*

## Parameters

- `action`: A content proposal action that indicates whether the user accepted, rejected, or deferred the content proposal.
- `animated`: A Boolean value that indicates whether the content proposal dismisses in an animated manner.
- `block`: An optional callback that the system calls when its hidden the conten proposal.

## Mentioned in

- [Presenting content proposals in tvOS](../presenting-content-proposals-in-tvos.md)

## Discussion

Call this method to indicate the user action when leaving this proposal.

## See Also

### Dismissing the proposal

- [`AVContentProposalAction`](../avcontentproposalaction.md) — Constant that indicate the action a user takes when dismissing a content proposal.
