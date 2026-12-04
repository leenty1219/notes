---
title: "MKOverlayView"
path: /documentation/mapkit/mkoverlayview
url: https://developer.apple.com/documentation/mapkit/mkoverlayview
kind: class
module: MapKit
platforms: "iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# MKOverlayView

*Class*

Defines the basic behavior associated with all overlay views.

**Availability:** iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
class MKOverlayView
```

## Overview

An overlay view provides the visual representation of an overlay object—that is, an object that conforms to the [`MKOverlay`](mkoverlay.md) protocol. This class defines the drawing infrastructure used by the map view but does not do any actual drawing. Subclasses are expected to override the [`drawMapRect:zoomScale:inContext:`](mkoverlayview/drawmaprect_zoomscale_incontext_~e05266.md) method in order to draw the contents of the overlay view.

The Map Kit framework provides several concrete instances of overlay views. Specifically, it provides overlay views for each of the concrete overlay objects. You can use one of these existing overlay views or define your own subclass if you want to draw the overlay contents differently.

In iOS 7 and later, use the [`MKOverlayRenderer`](mkoverlayrenderer.md) class to display overlays instead.

### Subclassing notes

You can subclass `MKOverlayView` to create overlays based on custom shapes and content. The only method subclasses are expected to override is the [`drawMapRect:zoomScale:inContext:`](mkoverlayview/drawmaprect_zoomscale_incontext_~e05266.md) method. However, if your class contains content that may not be ready for drawing right away, you should also override the [`canDrawMapRect:zoomScale:`](mkoverlayview/candrawmaprect_zoomscale_~61c565.md) method and use it to report when your class is ready and able to draw.

The implementation of your [`drawMapRect:zoomScale:inContext:`](mkoverlayview/drawmaprect_zoomscale_incontext_~e05266.md) method must be safe to run from multiple threads simultaneously. To improve performance, the map view may tile overlays that are large enough and distribute the rendering of each tile to separate threads.

## Relationships

### Inherits From

- [`UIView`](../uikit/uiview.md) — An object that manages the content for a rectangular area on the screen.

### Inherited By

- [`MKOverlayPathView`](mkoverlaypathview.md) — Represents a generic overlay that draws its contents using a Core Graphics path data type. *(deprecated)*

### Conforms To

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
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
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
- [`MKOverlayPathView`](mkoverlaypathview.md) — Represents a generic overlay that draws its contents using a Core Graphics path data type. *(deprecated)*
- [`MKPolygonView`](mkpolygonview.md) — Provides the visual representation for an [`MKPolygon`](mkpolygon.md) annotation object. *(deprecated)*
- [`MKPolylineView`](mkpolylineview.md) — Provides the visual representation for an [`MKPolyline`](mkpolyline.md) annotation object. *(deprecated)*
- [`MKPinAnnotationView`](mkpinannotationview.md) — An annotation view that displays a pin image on the map. *(deprecated)*
