---
title: "AVContentProposalAction"
path: /documentation/avkit/avcontentproposalaction
url: https://developer.apple.com/documentation/avkit/avcontentproposalaction
kind: enum
module: AVKit
platforms: "tvOS 9.0+"
---

# AVContentProposalAction

*Enumeration*

Constant that indicate the action a user takes when dismissing a content proposal.

**Availability:** tvOS 9.0+

```swift
enum AVContentProposalAction
```

## Topics

### Creating an action

- [`init(rawValue:)`](avcontentproposalaction/init(rawvalue_)~856649.md)

### Actions

- [`AVContentProposalAction.accept`](avcontentproposalaction/accept.md) — The user accepted the content proposal.
- [`AVContentProposalAction.reject`](avcontentproposalaction/reject.md) — The user rejected the content proposal.
- [`AVContentProposalAction.defer`](avcontentproposalaction/defer.md) — The user deferred the content proposal.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Content proposals and parental controls

- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md) — Display a preview of an upcoming media item at the conclusion of the currently playing media item.
- [Working with overlays and parental controls in tvOS](working-with-overlays-and-parental-controls-in-tvos.md) — Add interactive overlays, parental controls, and livestream channel flipping using a player view controller.
- [`AVContentProposal`](avcontentproposal.md) — An object that describes the content to propose playing after the current item finishes.
- [`AVContentProposalViewController`](avcontentproposalviewcontroller.md) — A view controller that proposes content to watch next.
