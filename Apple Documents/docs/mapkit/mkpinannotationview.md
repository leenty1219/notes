---
title: "MKPinAnnotationView"
path: /documentation/mapkit/mkpinannotationview
url: https://developer.apple.com/documentation/mapkit/mkpinannotationview
kind: class
module: MapKit
platforms: "iOS 3.0+ (deprecated 16.0), iPadOS 3.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.9+ (deprecated 13.0), tvOS 9.2+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)"
---

# MKPinAnnotationView

*Class*

An annotation view that displays a pin image on the map.

**Availability:** iOS 3.0+ (deprecated 16.0), iPadOS 3.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.9+ (deprecated 13.0), tvOS 9.2+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)

```swift
class MKPinAnnotationView
```

## Overview

Return instances of this class from the [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-8humz~3197c9.md) method of your map view delegate when you want to display a pin for one of your annotations. The pins displayed by this view are the same ones found in the Maps application. You can specify the type of pin you want to display and whether you want the pin to be animated into place.

> **Note**
>
>  In iOS 5.1 and earlier, the MapKit framework uses the Google Mobile Maps (GMM) service to provide map data. Use of specific classes of this framework (and their associated interfaces) is subject to the Google Mobile Maps terms of service, found at [http://code.google.com/apis/maps/iphone/terms.html](http://code.google.com/apis/maps/iphone/terms.html).

## Topics

### Getting Standard Pin Colors

- [`redPinColor()`](mkpinannotationview/redpincolor().md) — Returns the standard color for red pins. *(deprecated)*
- [`greenPinColor()`](mkpinannotationview/greenpincolor().md) — Returns the standard color for green pins. *(deprecated)*
- [`purplePinColor()`](mkpinannotationview/purplepincolor().md) — Returns the standard color for purple pins. *(deprecated)*
- [`MKPinAnnotationColor`](mkpinannotationcolor.md) — The supported colors for pin annotations. *(deprecated)*

### Getting and Setting Attributes

- [`pinTintColor`](mkpinannotationview/pintintcolor.md) — The color of the pin head. *(deprecated)*
- [`animatesDrop`](mkpinannotationview/animatesdrop.md) — A Boolean value indicating whether the annotation view is animated onto the screen. *(deprecated)*
- [`pinColor`](mkpinannotationview/pincolor.md) — The color of the pin head. *(deprecated)*

## Relationships

### Inherits From

- [`MKAnnotationView`](mkannotationview.md) — The visual representation of one of your annotation objects.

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

### Classes

- [`MKCircleView`](mkcircleview.md) — Provides the visual representation for an [`MKCircle`](mkcircle.md) annotation object. *(deprecated)*
- [`MKOverlayView`](mkoverlayview.md) — Defines the basic behavior associated with all overlay views. *(deprecated)*
- [`MKOverlayPathView`](mkoverlaypathview.md) — Represents a generic overlay that draws its contents using a Core Graphics path data type. *(deprecated)*
- [`MKPolygonView`](mkpolygonview.md) — Provides the visual representation for an [`MKPolygon`](mkpolygon.md) annotation object. *(deprecated)*
- [`MKPolylineView`](mkpolylineview.md) — Provides the visual representation for an [`MKPolyline`](mkpolyline.md) annotation object. *(deprecated)*
