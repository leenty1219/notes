---
title: "mapViewWillStartLoadingMap(_:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewwillstartloadingmap(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewwillstartloadingmap(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewWillStartLoadingMap(_:)

*Instance Method*

Tells the delegate that the specified map view is about to retrieve some map data.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewWillStartLoadingMap(_ mapView: MKMapView)
```

## Parameters

- `mapView`: The map view that begins loading the data.

## Discussion

The map view calls this method whenever it needs to download a new group of map tiles from the server. This typically occurs whenever you expose portions of the map by panning or zooming the content. You can use this method to mark the time that it takes for the map view to load the data.

## See Also

### Loading the map data

- [`mapViewDidFinishLoadingMap(_:)`](mapviewdidfinishloadingmap(__)~fd0520.md) — Tells the delegate when the specified map view successfully loads the needed map data.
- [`mapViewDidFailLoadingMap(_:withError:)`](mapviewdidfailloadingmap(__witherror_)~8e077a.md) — Tells the delegate that the specified view is unable to load the map data.
- [`mapViewWillStartRenderingMap(_:)`](mapviewwillstartrenderingmap(__)~7ca2d9.md) — Tells the delegate that the map view is about to start rendering some of its tiles.
- [`mapViewDidFinishRenderingMap(_:fullyRendered:)`](mapviewdidfinishrenderingmap(__fullyrendered_)~f97a33.md) — Tells the delegate when the map view finishes rendering all visible tiles.
