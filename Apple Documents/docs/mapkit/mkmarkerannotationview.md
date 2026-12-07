---
title: "MKMarkerAnnotationView"
path: /documentation/mapkit/mkmarkerannotationview
url: https://developer.apple.com/documentation/mapkit/mkmarkerannotationview
kind: class
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+"
---

# MKMarkerAnnotationView

*Class*

An annotation view that displays a balloon-shaped marker at the designated location.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 11.0+, visionOS 1.0+

```swift
class MKMarkerAnnotationView
```

## Overview

Return an instance of this class from the [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-8humz~3197c9.md) method of your map view delegate when you want to display the same types of markers used in the Maps app.

The default [`displayPriority`](mkannotationview/displaypriority.md) for an instance of this class is [`defaultLow`](mkfeaturedisplaypriority/defaultlow.md).

## Topics

### Setting the Marker Color

- [`markerTintColor`](mkmarkerannotationview/markertintcolor.md) — The background color of the marker balloon.

### Setting the Marker Content

- [`glyphText`](mkmarkerannotationview/glyphtext.md) — The text to display in the marker balloon.
- [`glyphImage`](mkmarkerannotationview/glyphimage.md) — An image to display in the marker balloon.
- [`glyphTintColor`](mkmarkerannotationview/glyphtintcolor.md) — The color to apply to the glyph text or image.
- [`selectedGlyphImage`](mkmarkerannotationview/selectedglyphimage.md) — An image to display when the user selects the marker.

### Setting the Visibility

- [`titleVisibility`](mkmarkerannotationview/titlevisibility.md) — The visibility of the title text rendered beneath the marker balloon.
- [`subtitleVisibility`](mkmarkerannotationview/subtitlevisibility.md) — The visibility of the subtitle text rendered beneath the marker balloon.
- [`MKFeatureVisibility`](mkfeaturevisibility.md) — Constants that indicate the visibility of different map features.

### Animating the Marker onto the Screen

- [`animatesWhenAdded`](mkmarkerannotationview/animateswhenadded.md) — A Boolean that indicates whether the marker animates into position onscreen.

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

### Location annotations

- [Annotating a Map with Custom Data](annotating-a-map-with-custom-data.md) — Annotate a map with location-specific data using default and customized annotation views and callouts.
- [`MKPointAnnotation`](mkpointannotation.md) — A string-based piece of location-specific data that you apply to a specific point on a map.
- [`MKMapItemAnnotation`](mkmapitemannotation.md) — An annotation that represents a map item
- [`MKPinAnnotationView`](mkpinannotationview.md) — An annotation view that displays a pin image on the map. *(deprecated)*
