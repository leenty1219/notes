---
title: "MKMapViewDelegate"
path: /documentation/mapkit/mkmapviewdelegate
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate
kind: protocol
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# MKMapViewDelegate

*Protocol*

Optional methods that you use to receive map-related update messages.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
@MainActor protocol MKMapViewDelegate : NSObjectProtocol
```

## Overview

Because many map operations require the [`MKMapView`](mkmapview.md) class to load data asynchronously, the map view calls these methods to notify your app when specific operations complete. The map view also uses these methods to request annotation and overlay views, and to manage interactions with those views.

Before releasing an [`MKMapView`](mkmapview.md) object that you set a delegate for, remember to set that object’s [`delegate`](mkmapview/delegate.md) property to `nil`. MapKit calls all of your delegate methods on the app’s main thread.

## Topics

### Responding to map position changes

- [`mapView(_:regionWillChangeAnimated:)`](mkmapviewdelegate/mapview(__regionwillchangeanimated_)~e79d71.md) — Tells the delegate when the region the map view is displaying is about to change.
- [`mapViewDidChangeVisibleRegion(_:)`](mkmapviewdelegate/mapviewdidchangevisibleregion(__)~651726.md) — Tells the delegate when the map view’s visible region changes.
- [`mapView(_:regionDidChangeAnimated:)`](mkmapviewdelegate/mapview(__regiondidchangeanimated_)~27ea40.md) — Tells the delegate when the region the map view is displaying changes.

### Loading the map data

- [`mapViewWillStartLoadingMap(_:)`](mkmapviewdelegate/mapviewwillstartloadingmap(__)~9a2014.md) — Tells the delegate that the specified map view is about to retrieve some map data.
- [`mapViewDidFinishLoadingMap(_:)`](mkmapviewdelegate/mapviewdidfinishloadingmap(__)~fd0520.md) — Tells the delegate when the specified map view successfully loads the needed map data.
- [`mapViewDidFailLoadingMap(_:withError:)`](mkmapviewdelegate/mapviewdidfailloadingmap(__witherror_)~8e077a.md) — Tells the delegate that the specified view is unable to load the map data.
- [`mapViewWillStartRenderingMap(_:)`](mkmapviewdelegate/mapviewwillstartrenderingmap(__)~7ca2d9.md) — Tells the delegate that the map view is about to start rendering some of its tiles.
- [`mapViewDidFinishRenderingMap(_:fullyRendered:)`](mkmapviewdelegate/mapviewdidfinishrenderingmap(__fullyrendered_)~f97a33.md) — Tells the delegate when the map view finishes rendering all visible tiles.

### Tracking the user’s location

- [`mapViewWillStartLocatingUser(_:)`](mkmapviewdelegate/mapviewwillstartlocatinguser(__)~0331b1.md) — Tells the delegate that the map view is about to start tracking the user’s location.
- [`mapViewDidStopLocatingUser(_:)`](mkmapviewdelegate/mapviewdidstoplocatinguser(__)~c4063d.md) — Tells the delegate when the map view stops tracking the user’s location.
- [`mapView(_:didUpdate:)`](mkmapviewdelegate/mapview(__didupdate_)~ca9656.md) — Tells the delegate when the map view updates the user’s location.
- [`mapView(_:didFailToLocateUserWithError:)`](mkmapviewdelegate/mapview(__didfailtolocateuserwitherror_)~16b0b5.md) — Tells the delegate when an attempt to locate the user’s location fails.
- [`mapView(_:didChange:animated:)`](mkmapviewdelegate/mapview(__didchange_animated_)~1ff054.md) — Tells the delegate when the user-tracking mode changes.

### Managing annotation views

- [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-8humz~3197c9.md) — Returns the view associated with the specified annotation object.
- [`mapView(_:didAdd:)`](mkmapviewdelegate/mapview(__didadd_)-44xon~40ff2b.md) — Tells the delegate when the map view adds one or more annotation views to the map.
- [`mapView(_:annotationView:calloutAccessoryControlTapped:)`](mkmapviewdelegate/mapview(__annotationview_calloutaccessorycontroltapped_)~fc0fae.md) — Tells the delegate when the user taps one of the annotation view’s accessory buttons.
- [`mapView(_:clusterAnnotationForMemberAnnotations:)`](mkmapviewdelegate/mapview(__clusterannotationformemberannotations_)~6e7172.md) — Asks the delegate to provide a cluster annotation object for the specified annotations.

### Dragging an annotation view

- [`mapView(_:annotationView:didChange:fromOldState:)`](mkmapviewdelegate/mapview(__annotationview_didchange_fromoldstate_)~4da99f.md) — Tells the delegate when the drag state of one of its annotation views changes.

### Selecting annotations and annotations views

- [`mapView(_:didSelect:)`](mkmapviewdelegate/mapview(__didselect_)-41by3~ae16b8.md) — Tells the delegate when the user selects one or more of its annotation views.
- [`mapView(_:didDeselect:)`](mkmapviewdelegate/mapview(__diddeselect_)-yo7q~9b1e51.md) — Tells the delegate when the user deselects one or more of its annotation views.
- [`mapView(_:didDeselect:)`](mkmapviewdelegate/mapview(__diddeselect_)-4ldss~332ce7.md) — Tells the delegate when the user deselects one or more annotations.
- [`mapView(_:didSelect:)`](mkmapviewdelegate/mapview(__didselect_)-9km43~d4e33b.md) — Tells the delegate when the user selects one or more annotations.
- [`selectableMapFeatures`](mkmapview/selectablemapfeatures.md) — The property that describes which selectable features the map responds to.

### Managing the display of overlays

- [`mapView(_:selectionAccessoryFor:)`](mkmapviewdelegate/mapview(__selectionaccessoryfor_)~1b76cb.md) — Specifies the accessory to display for a selected annotation
- [`mapView(_:rendererFor:)`](mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) — Asks the delegate for a renderer object to use when drawing the specified overlay.
- [`mapView(_:didAdd:)`](mkmapviewdelegate/mapview(__didadd_)-793gj~c80f84.md) — Tells the delegate when the map view adds one or more renderer objects to the map.
- [`mapView(_:viewFor:)`](mkmapviewdelegate/mapview(__viewfor_)-6j267~ddd467.md) — Asks the delegate for the overlay view to use when displaying the specified overlay object. *(deprecated)*
- [`mapView(_:didAddOverlayViews:)`](mkmapviewdelegate/mapview(__didaddoverlayviews_)~6884ef.md) — Tells the delegate when the map adds one or more overlay views to the map. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Customizing the map view behavior

- [`delegate`](mkmapview/delegate.md) — The receiver’s delegate.
