---
title: "SiriTipUIView"
path: /documentation/appintents/siritipuiview
url: https://developer.apple.com/documentation/appintents/siritipuiview
kind: class
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, visionOS"
---

# SiriTipUIView

*Class*

A view that displays the phrase a person uses to invoke an App Shortcut.

**Availability:** iOS 16.0+, iPadOS 16.0+, visionOS

```swift
@MainActor @objc @preconcurrency final class SiriTipUIView
```

## Overview

You must call [`setIntent(intent:)`](siritipuiview/setintent(intent_)~489cfd.md) before displaying the view.

## Topics

### Creating a tip view

- [`init(style:)`](siritipuiview/init(style_)~81abce.md) — A view that displays the phrase for an App Shortcut.

### Getting the view style

- [`style`](siritipuiview/style.md) — The style to use for the view.
- [`SiriTipViewStyle`](siritipviewstyle.md) — The styles to apply to the tip views you use to display spoken phrases.

### Getting the view’s configuration

- [`allowsDismissal`](siritipuiview/allowsdismissal.md) — Indicates if the tip view should display a dismissal button
- [`isPresented`](siritipuiview/ispresented.md) — Determines if the view should be presented to the user.

### Instance Properties

- [`intrinsicContentSize`](siritipuiview/intrinsiccontentsize.md)

### Instance Methods

- [`didMoveToWindow()`](siritipuiview/didmovetowindow().md)
- [`setIntent(intent:)`](siritipuiview/setintent(intent_)~489cfd.md) — Sets an `AppIntent` for this view. This must be called before presenting the view.
- [`sizeThatFits(_:)`](siritipuiview/sizethatfits(__)~fa68f1.md)

## Relationships

### Inherits From

- [`UIView`](../uikit/uiview.md) — An object that manages the content for a rectangular area on the screen.

### Conforms To

- [`AppEntityAnnotatable`](appentityannotatable.md) — An interface that system types adopt and use to manage their relationship to app entities.
- [`CALayerDelegate`](../quartzcore/calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CLBodyIdentifiable`](../corelocation/clbodyidentifiable.md) — A type that identifies a physical body or view for heading calculations.
- [`CMBodyIdentifiable`](../coremotion/cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`UIAccessibilityIdentification`](../uikit/uiaccessibilityidentification.md) — Methods that associate a unique identifier with elements in your user interface.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearance`](../uikit/uiappearance.md) — A collection of methods that gives you access to the appearance proxy for a class.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UICoordinateSpace`](../uikit/uicoordinatespace.md) — A set of methods for converting between different frames of reference on a screen.
- [`UIDynamicItem`](../uikit/uidynamicitem.md) — A set of methods that can make a custom object eligible to participate in UIKit Dynamics.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIFocusItem`](../uikit/uifocusitem.md) — An object that can become focused.
- [`UIFocusItemContainer`](../uikit/uifocusitemcontainer.md) — The container responsible for providing geometric context to focus items within a given focus environment.
- [`UILargeContentViewerItem`](../uikit/uilargecontentvieweritem.md) — Methods that provide details about how to display your custom content in the large content viewer.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIPopoverPresentationControllerSourceItem`](../uikit/uipopoverpresentationcontrollersourceitem.md) — A type that can be an anchor for a popover presentation controller.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Tip views

- [`SiriTipView`](siritipview.md) — A SwiftUI view that displays the phrase someone uses to invoke an App Shortcut.
- [`SiriTipViewStyle`](siritipviewstyle.md) — The styles to apply to the tip views you use to display spoken phrases.
