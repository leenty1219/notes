---
title: "MKAnnotationView"
path: /documentation/mapkit/mkannotationview
url: https://developer.apple.com/documentation/mapkit/mkannotationview
kind: class
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKAnnotationView

*Class*

The visual representation of one of your annotation objects.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKAnnotationView
```

## Overview

*Annotation views* are loosely coupled to a corresponding *annotation object*, which is an object that conforms to the [`MKAnnotation`](mkannotation.md) protocol. When an annotation’s coordinate point is in the map’s visible region, the map view asks its delegate to provide a corresponding annotation view. MapKit may recycle annotation views and put them into a reuse queue that the map view maintains.

The most efficient way to provide the content for an annotation view is to set its [`image`](mkannotationview/image.md) property. The annotation view sizes itself automatically to the image you specify and draws that image for its contents. Because it’s a view, you can also override the [`draw(_:)`](../uikit/uiview/draw(__)~adf3a2.md) method and draw your view’s content manually. If you choose to override [`draw(_:)`](../uikit/uiview/draw(__)~adf3a2.md) directly and you don’t specify a custom image in the [`image`](mkannotationview/image.md) property, the annotation view sets the width and height of the annotation view’s frame to `0` by default. Before the framework can draw your custom content, you need to set the width and height to nonzero values by modifying the view’s [`frame`](../uikit/uiview/frame.md) property. In general, if your content consists entirely of static images, it’s more efficient to set the [`image`](mkannotationview/image.md) property and change it as necessary than to draw the images yourself.

Annotation views anchor to the map at the point that their associated annotation object specifies. Although they scroll with the map contents, annotation views reside in a separate display layer and don’t scale when the size of the visible map region changes.

Additionally, annotation views support the concept of a *selection state*, which determines whether the map displays the annotation view as unselected, selected, or selected and displaying a standard callout view. The user toggles between the selection states through interactions with the annotation view. In the unselected state, the map displays the annotation view, but doesn’t highlight it. In the selected state, the framework highlights the annotation, but doesn’t display the callout. Finally, the map view can display the annotation with both a highlight and a callout. The callout view displays additional information, such as a title string and controls for viewing more information. The annotation object provides the title information, but your annotation view is responsible for providing any custom controls. For more information, see the [Subclassing notes](mkannotationview.md#Subclassing-notes) section below.

### Reuse annotation views

The design of annotation views enables their reuse as the user (or your app) changes the visible map region. The reuse of annotation views provides significant performance improvements during scrolling by avoiding the creation of new view objects during this time-critical operation. For this reason, don’t tightly couple annotation views to the contents of their associated annotation. Instead, use the properties of an annotation view (or setter methods) to configure the view for a new annotation object.

Whenever you initialize a new annotation view, specify a reuse identifier for that view. When the framework no longer needs annotation views, the map view may put them into a reuse queue. As the framework adds new annotations to the map view, the delegate object can then dequeue and reconfigure an existing view (rather than create a new one) using the [`dequeueReusableAnnotationView(withIdentifier:)`](mkmapview/dequeuereusableannotationview(withidentifier_)~49fb2e.md) method of [`MKMapView`](mkmapview.md).

### Subclassing notes

You can use the `MKAnnotationView` class as-is or subclass it to provide custom behavior as necessary. The [`image`](mkannotationview/image.md) property of the class lets you set the appearance of the annotation view without subclassing directly. You might also create custom subclasses as a convenience and use them to put the annotation view in a known state.

There are no special requirements for subclassing `MKAnnotationView`. However, the following list includes some reasons you might want to subclass, and the methods to override to implement the desired behavior:

- To put the annotation view into a consistent state, provide a custom initialization method. Your custom initialization method then calls [`init(annotation:reuseIdentifier:)`](mkannotationview/init(annotation_reuseidentifier_)~ebac97.md) to initialize the superclass.
- To provide custom callout views, override the [`leftCalloutAccessoryView`](mkannotationview/leftcalloutaccessoryview.md) method and use it to return the views.

If you support draggable annotation views in iOS, your subclass is responsible for changing the value in the [`dragState`](mkannotationview/dragstate-swift.property.md) property to appropriate values at key transition points in the drag operation. For more information, see the description of that property.

## Topics

### Creating and preparing an annotation view

- [`init(annotation:reuseIdentifier:)`](mkannotationview/init(annotation_reuseidentifier_)~ebac97.md) — Creates and returns a new annotation view.
- [`init(coder:)`](mkannotationview/init(coder_)~4dd5ba.md) — Creates an annotation view using data from the specified unarchiver.
- [`prepareForReuse()`](mkannotationview/prepareforreuse().md) — Calls this method when removing the view from the reuse queue.
- [`prepareForDisplay()`](mkannotationview/preparefordisplay().md) — Notifies the annotation view that the map view is about to display it.

### Setting the priority for display

- [`displayPriority`](mkannotationview/displaypriority.md) — The display priority of the annotation view.
- [`MKFeatureDisplayPriority`](mkfeaturedisplaypriority.md) — Constants that indicates the display priority for annotations.
- [`zPriority`](mkannotationview/zpriority.md) — The relative importance of the annotation view when in an unselected state with respect to its ordering along the z-axis.
- [`selectedZPriority`](mkannotationview/selectedzpriority.md) — The relative importance of the annotation view when in a selected state with respect to its ordering along the z-axis.
- [`MKAnnotationViewZPriority`](mkannotationviewzpriority.md) — Constants that indicates the priority for ordering overlapping annotation views.

### Getting and setting attributes

- [`isEnabled`](mkannotationview/isenabled.md) — A Boolean value that indicates whether the annotation is in an enabled state.
- [`image`](mkannotationview/image.md) — The image the annotation view displays.
- [`isHighlighted`](mkannotationview/ishighlighted.md) — A Boolean value that indicates whether the map view highlights the annotation view.
- [`annotation`](mkannotationview/annotation.md) — The annotation object associated with the view.
- [`centerOffset`](mkannotationview/centeroffset.md) — The offset (in points) at which to display the view.
- [`calloutOffset`](mkannotationview/calloutoffset.md) — The offset (in points) at which to place the callout.
- [`reuseIdentifier`](mkannotationview/reuseidentifier.md) — The string that identifies that the annotation view is reusable.

### Managing the selection state

- [`setSelected(_:animated:)`](mkannotationview/setselected(__animated_)~52d24e.md) — Sets the selection state of the annotation view.
- [`isSelected`](mkannotationview/isselected.md) — A Boolean value that indicates whether the annotation view is in a selected state.

### Managing callout views

- [`accessoryOffset`](mkannotationview/accessoryoffset.md) — An offset that changes the accessory’s default anchor point.
- [`canShowCallout`](mkannotationview/canshowcallout.md) — A Boolean value that indicates whether the annotation view is able to display extra information in a callout.
- [`leftCalloutAccessoryView`](mkannotationview/leftcalloutaccessoryview.md) — The view to display on the left side of the standard callout.
- [`rightCalloutAccessoryView`](mkannotationview/rightcalloutaccessoryview.md) — The view to display on the right side of the standard callout.
- [`detailCalloutAccessoryView`](mkannotationview/detailcalloutaccessoryview.md) — The detail accessory view to use in the standard callout.
- [`leftCalloutOffset`](mkannotationview/leftcalloutoffset.md) — The offset in points from the middle-left of the annotation view.
- [`rightCalloutOffset`](mkannotationview/rightcalloutoffset.md) — The offset in points from the middle-right of the annotation view.

### Supporting drag operations

- [`isDraggable`](mkannotationview/isdraggable.md) — A Boolean value that indicates whether the annotation view is draggable.
- [`setDragState(_:animated:)`](mkannotationview/setdragstate(__animated_)~b0bcb7.md) — Sets the drag state for the annotation view.
- [`dragState`](mkannotationview/dragstate-swift.property.md) — The drag state of the annotation view.

### Managing collisions between annotation views

- [`collisionMode`](mkannotationview/collisionmode-swift.property.md) — The collision mode to use when interpreting the collision frame rectangle.
- [`MKAnnotationView.CollisionMode`](mkannotationview/collisionmode-swift.enum.md) — Constants that indicates how to interpret the collision frame rectangle of an annotation view.

### Clustering annotation views

- [Decluttering a Map with MapKit Annotation Clustering](decluttering-a-map-with-mapkit-annotation-clustering.md) — Enhance the readability of a map by replacing overlapping annotations with a clustering annotation view.
- [`clusteringIdentifier`](mkannotationview/clusteringidentifier.md) — An identifier that determines whether the annotation view participates in clustering.
- [`cluster`](mkannotationview/cluster.md) — The clustering annotation view that replaces the annotation view.

### Constants

- [`MKAnnotationView.DragState`](mkannotationview/dragstate-swift.enum.md) — Constants that indicate the drag state of an annotation view.

## Relationships

### Inherits From

- [`NSView`](../appkit/nsview.md) — The infrastructure for drawing, printing, and handling events in an app.
- [`UIView`](../uikit/uiview.md) — An object that manages the content for a rectangular area on the screen.

### Inherited By

- [`MKMarkerAnnotationView`](mkmarkerannotationview.md) — An annotation view that displays a balloon-shaped marker at the designated location.
- [`MKPinAnnotationView`](mkpinannotationview.md) — An annotation view that displays a pin image on the map. *(deprecated)*
- [`MKUserLocationView`](mkuserlocationview.md) — A configurable annotation that shows the user’s location using the default MapKit style.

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

### Shared behavior

- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
