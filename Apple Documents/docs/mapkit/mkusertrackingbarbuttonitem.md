---
title: "MKUserTrackingBarButtonItem"
path: /documentation/mapkit/mkusertrackingbarbuttonitem
url: https://developer.apple.com/documentation/mapkit/mkusertrackingbarbuttonitem
kind: class
module: MapKit
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# MKUserTrackingBarButtonItem

*Class*

A specialized bar button item that allows the user to toggle whether the map tracks to the heading the user is facing.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class MKUserTrackingBarButtonItem
```

## Overview

Tapping the button lets the user toggles between modes for displaying the map with and without the current heading applied. The button also reflects the current user tracking mode if set elsewhere. This bar button item is associated to a single map view.

## Topics

### Creating a user tracking bar button item

- [`init(mapView:)`](mkusertrackingbarbuttonitem/init(mapview_)~ff8812.md) — Initializes a newly created bar button item with the specified map view.

### Accessing the owning map

- [`mapView`](mkusertrackingbarbuttonitem/mapview.md) — The map view associated with this bar button item.

## Relationships

### Inherits From

- [`UIBarButtonItem`](../uikit/uibarbuttonitem.md) — A specialized button for placement on a toolbar, navigation bar, or shortcuts bar.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`UIAccessibilityIdentification`](../uikit/uiaccessibilityidentification.md) — Methods that associate a unique identifier with elements in your user interface.
- [`UIAppearance`](../uikit/uiappearance.md) — A collection of methods that gives you access to the appearance proxy for a class.
- [`UIPopoverPresentationControllerSourceItem`](../uikit/uipopoverpresentationcontrollersourceitem.md) — A type that can be an anchor for a popover presentation controller.
- [`UISpringLoadedInteractionSupporting`](../uikit/uispringloadedinteractionsupporting.md) — The interface that determines if an object supports a spring-loaded interaction for drag and drop activities.

## See Also

### Map customization

- [`MKMapCamera`](mkmapcamera.md) — A virtual camera for defining the appearance of the map.
- [`MKCompassButton`](mkcompassbutton.md) — A specialized view that displays the compass heading for its associated map.
- [`MKScaleView`](mkscaleview.md) — A specialized view that displays the scale information for its associated map.
- [`MKZoomControl`](mkzoomcontrol.md) — A specialized view that displays and controls the zoom level of the map view.
- [`MKPitchControl`](mkpitchcontrol.md) — A specialized view that displays and controls the pitch angle of the map view.
- [`MKUserTrackingButton`](mkusertrackingbutton.md) — A specialized button that allows the user to toggle whether the map tracks to the heading the user is facing.
