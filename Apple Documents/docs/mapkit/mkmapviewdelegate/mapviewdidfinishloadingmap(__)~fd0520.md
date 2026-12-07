---
title: "mapViewDidFinishLoadingMap(_:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewdidfinishloadingmap(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewdidfinishloadingmap(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewDidFinishLoadingMap(_:)

*Instance Method*

Tells the delegate when the specified map view successfully loads the needed map data.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewDidFinishLoadingMap(_ mapView: MKMapView)
```

## Parameters

- `mapView`: The map view that starts the load operation.

## Discussion

The map view calls this method when it finishes reloading the map tiles associated with the current request. The map view requests map tiles when a new visible area scrolls into view and tiles aren’t already available. The map may also request map tiles for portions of the map that aren’t currently visible. For example, the map view may load tiles immediately surrounding the currently visible area as needed to handle small pans by the user.

## See Also

### Loading the map data

- [`mapViewWillStartLoadingMap(_:)`](mapviewwillstartloadingmap(__)~9a2014.md) — Tells the delegate that the specified map view is about to retrieve some map data.
- [`mapViewDidFailLoadingMap(_:withError:)`](mapviewdidfailloadingmap(__witherror_)~8e077a.md) — Tells the delegate that the specified view is unable to load the map data.
- [`mapViewWillStartRenderingMap(_:)`](mapviewwillstartrenderingmap(__)~7ca2d9.md) — Tells the delegate that the map view is about to start rendering some of its tiles.
- [`mapViewDidFinishRenderingMap(_:fullyRendered:)`](mapviewdidfinishrenderingmap(__fullyrendered_)~f97a33.md) — Tells the delegate when the map view finishes rendering all visible tiles.
