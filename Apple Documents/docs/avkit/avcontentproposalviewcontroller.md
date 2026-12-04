---
title: "AVContentProposalViewController"
path: /documentation/avkit/avcontentproposalviewcontroller
url: https://developer.apple.com/documentation/avkit/avcontentproposalviewcontroller
kind: class
module: AVKit
platforms: "tvOS 10.0+"
---

# AVContentProposalViewController

*Class*

A view controller that proposes content to watch next.

**Availability:** tvOS 10.0+

```swift
@MainActor class AVContentProposalViewController
```

## Mentioned in

- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md)

## Overview

Subclass this class to define the user interface for your content proposal.

## Topics

### Configuring the proposal

- [`contentProposal`](avcontentproposalviewcontroller/contentproposal.md) — A prosal of content to play.
- [`AVContentProposal`](avcontentproposal.md) — An object that describes the content to propose playing after the current item finishes.
- [`dateOfAutomaticAcceptance`](avcontentproposalviewcontroller/dateofautomaticacceptance.md) — The date that the system automatically accepts a proposal if the user doesn’t intervene.
- [`playerLayoutGuide`](avcontentproposalviewcontroller/playerlayoutguide.md) — A layout guide that tracks the size and location of the player view.
- [`preferredPlayerViewFrame`](avcontentproposalviewcontroller/preferredplayerviewframe.md) — The preferred presentation frame of the player view while the content proposal is active.

### Dismissing the proposal

- [`dismissContentProposal(for:animated:completion:)`](avcontentproposalviewcontroller/dismisscontentproposal(for_animated_completion_)~ccdae7.md) — Dismisses the current content proposal.
- [`AVContentProposalAction`](avcontentproposalaction.md) — Constant that indicate the action a user takes when dismissing a content proposal.

### Accessing the player view controller

- [`playerViewController`](avcontentproposalviewcontroller/playerviewcontroller.md) — The player view controller that presents a content proposal.

## Relationships

### Inherits From

- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContentContainer`](../uikit/uicontentcontainer.md) — A set of methods for adapting the contents of your view controllers to size and trait changes.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UIStateRestoring`](../uikit/uistaterestoring.md) — Methods for adding objects to your state restoration archives.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Content proposals and parental controls

- [Presenting content proposals in tvOS](presenting-content-proposals-in-tvos.md) — Display a preview of an upcoming media item at the conclusion of the currently playing media item.
- [Working with overlays and parental controls in tvOS](working-with-overlays-and-parental-controls-in-tvos.md) — Add interactive overlays, parental controls, and livestream channel flipping using a player view controller.
- [`AVContentProposal`](avcontentproposal.md) — An object that describes the content to propose playing after the current item finishes.
- [`AVContentProposalAction`](avcontentproposalaction.md) — Constant that indicate the action a user takes when dismissing a content proposal.
