---
title: "AVContentProposal"
path: /documentation/avkit/avcontentproposal
url: https://developer.apple.com/documentation/avkit/avcontentproposal
kind: class
module: AVKit
platforms: "tvOS 10.0+"
---

# AVContentProposal

*Class*

An object that describes the content to propose playing after the current item finishes.

**Availability:** tvOS 10.0+

```swift
class AVContentProposal
```

## Mentioned in

- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md)

## Overview

A content proposal object models the data about the proposed content such as its title, preview image, presentation time, and content URL. You make a content proposal eligible for presentation by setting it as the [`nextContentProposal`](../avfoundation/avplayeritem/nextcontentproposal.md) of the current [`AVPlayerItem`](../avfoundation/avplayeritem.md).

```swift
let proposal = AVContentProposal(contentTimeForTransition: time,
                                 title: title,
                                 previewImage: image)
// Set the proposal as the nextContentProposal of the current player item
currentPlayerItem.nextContentProposal = proposal
```

## Topics

### Creating a content proposal

- [`init(contentTimeForTransition:title:previewImage:)`](avcontentproposal/init(contenttimefortransition_title_previewimage_)~36db4a.md) — Creates a new content proposal with the specified transition time, title, and preview image.

### Configuring the content proposal

- [`contentTimeForTransition`](avcontentproposal/contenttimefortransition.md) — The time within the timeline of the current player item when the content proposal presentation should begin.
- [`title`](avcontentproposal/title.md) — The title of the proposed content.
- [`previewImage`](avcontentproposal/previewimage.md) — The preview image of the proposed item.
- [`metadata`](avcontentproposal/metadata.md) — Optional custom metadata associated with the proposed item.
- [`automaticAcceptanceInterval`](avcontentproposal/automaticacceptanceinterval.md) — The interval between the time playback ends and automatic acceptance of this content proposal.
- [`url`](avcontentproposal/url.md) — The URL of the proposed content.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Content proposals and parental controls

- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md) — Display a preview of an upcoming media item at the conclusion of the currently playing media item.
- [Working with overlays and parental controls in tvOS](working-with-overlays-and-parental-controls-in-tvos.md) — Add interactive overlays, parental controls, and livestream channel flipping using a player view controller.
- [`AVContentProposalAction`](avcontentproposalaction.md) — Constant that indicate the action a user takes when dismissing a content proposal.
- [`AVContentProposalViewController`](avcontentproposalviewcontroller.md) — A view controller that proposes content to watch next.
