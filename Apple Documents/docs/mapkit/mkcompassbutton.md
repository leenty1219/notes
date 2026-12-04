---
title: "MKCompassButton"
path: /documentation/mapkit/mkcompassbutton
url: https://developer.apple.com/documentation/mapkit/mkcompassbutton
kind: class
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 11.0+, visionOS 1.0+"
---

# MKCompassButton

*Class*

A specialized view that displays the compass heading for its associated map.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 11.0+, visionOS 1.0+

```swift
class MKCompassButton
```

## Overview

Use this class when you want to incorporate a standard compass button into your own view hierarchy. A compass button reflects the current orientation of its associated map view. Tapping the compass button reorients the map so that due north is at the top of the map view.

## Topics

### Creating a compass button

- [`init(mapView:)`](mkcompassbutton/init(mapview_)~ff8812.md) — Creates a compass button and associates it with the specified map view.

### Getting the compass attributes

- [`mapView`](mkcompassbutton/mapview.md) — The map view that provides the heading information for the compass button.
- [`compassVisibility`](mkcompassbutton/compassvisibility.md) — The visibility of the compass button.
- [`MKFeatureVisibility`](mkfeaturevisibility.md) — Constants that indicate the visibility of different map features.

## Relationships

### Inherits From

- [`NSView`](../appkit/nsview.md) — The infrastructure for drawing, printing, and handling events in an app.
- [`UIView`](../uikit/uiview.md) — An object that manages the content for a rectangular area on the screen.

### Conforms To

- [`CALayerDelegate`](../quartzcore/calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CLBodyIdentifiable`](../corelocation/clbodyidentifiable.md) — A type that identifies a physical body or view for heading calculations.
- [`CMBodyIdentifiable`](../coremotion/cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSAccessibilityElementProtocol`](../appkit/nsaccessibilityelementprotocol.md) — A role-based protocol that declares the minimum interface necessary to interact with an assistive app.
- [`NSAccessibilityProtocol`](../appkit/nsaccessibilityprotocol.md) — The complete list of properties and methods for accessible elements.
- [`NSAnimatablePropertyContainer`](../appkit/nsanimatablepropertycontainer.md) — A set of methods that defines a way to add animation to an existing class with a minimum of API impact.
- [`NSAppearanceCustomization`](../appkit/nsappearancecustomization.md) — A set of methods for getting and setting the appearance attributes of a view.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSDraggingDestination`](../appkit/nsdraggingdestination.md) — A set of methods that the destination object (or recipient) of a dragged image must implement.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSStandardKeyBindingResponding`](../appkit/nsstandardkeybindingresponding.md) — Methods that responder subclasses implement to support key binding commands, such as inserting tabs and newlines, or moving the insertion point.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`NSUserActivityRestoring`](../appkit/nsuseractivityrestoring.md) — A protocol that marks classes to restore the state of your app to continue a user activity.
- [`NSUserInterfaceItemIdentification`](../appkit/nsuserinterfaceitemidentification.md) — A set of methods used to associate a unique identifier with objects in your user interface.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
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

### Map customization

- [`MKMapCamera`](mkmapcamera.md) — A virtual camera for defining the appearance of the map.
- [`MKScaleView`](mkscaleview.md) — A specialized view that displays the scale information for its associated map.
- [`MKZoomControl`](mkzoomcontrol.md) — A specialized view that displays and controls the zoom level of the map view.
- [`MKPitchControl`](mkpitchcontrol.md) — A specialized view that displays and controls the pitch angle of the map view.
- [`MKUserTrackingButton`](mkusertrackingbutton.md) — A specialized button that allows the user to toggle whether the map tracks to the heading the user is facing.
- [`MKUserTrackingBarButtonItem`](mkusertrackingbarbuttonitem.md) — A specialized bar button item that allows the user to toggle whether the map tracks to the heading the user is facing.
