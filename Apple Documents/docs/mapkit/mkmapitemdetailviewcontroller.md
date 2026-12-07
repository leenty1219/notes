---
title: "MKMapItemDetailViewController"
path: /documentation/mapkit/mkmapitemdetailviewcontroller
url: https://developer.apple.com/documentation/mapkit/mkmapitemdetailviewcontroller
kind: class
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# MKMapItemDetailViewController

*Class*

An object that displays detailed information about a map item.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
class MKMapItemDetailViewController
```

## Overview

The view controller presents modally and displays place information such as addresses and phone numbers.

This class doesn’t support subclassing. The view hierarchy for this class is private and must not be modified.

## Topics

### Creating a map item detail view controller

- [`init(mapItem:)`](mkmapitemdetailviewcontroller/init(mapitem_)~51d1d9.md) — Create a map item detail view controller.
- [`init(mapItem:displaysMap:)`](mkmapitemdetailviewcontroller/init(mapitem_displaysmap_)~468877.md) — Create a map item detail view controller

### Dismissing the map item detail interface

- [`delegate`](mkmapitemdetailviewcontroller/delegate.md) — The map item detail view controller’s delegate.

### Getting and setting the map item

- [`mapItem`](mkmapitemdetailviewcontroller/mapitem.md) — The map item to display.

## Relationships

### Inherits From

- [`NSViewController`](../appkit/nsviewcontroller.md) — A controller that manages a view, typically loaded from a nib file.
- [`UIViewController`](../uikit/uiviewcontroller.md) — An object that manages a view hierarchy for your UIKit app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSEditor`](../appkit/nseditor.md)
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSeguePerforming`](../appkit/nssegueperforming.md) — A set of methods that support the mediation of a custom segue.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UIContentContainer`](../uikit/uicontentcontainer.md) — A set of methods for adapting the contents of your view controllers to size and trait changes.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UIStateRestoring`](../uikit/uistaterestoring.md) — Methods for adding objects to your state restoration archives.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.

## See Also

### Place information

- [`MKMapItemDetailViewControllerDelegate`](mkmapitemdetailviewcontrollerdelegate.md) — The methods that you use to receive events from an associated map view controller.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle`](mkselectionaccessory/mapitemdetailpresentationstyle.md) — The type of map item detail accessory presentation to use.
- [`MKSelectionAccessory`](mkselectionaccessory.md) — The type of accessory to display for a selected annotation.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle`](mkselectionaccessory/mapitemdetailpresentationstyle/calloutstyle.md) — The style to use for a map item detail callout presentation.
