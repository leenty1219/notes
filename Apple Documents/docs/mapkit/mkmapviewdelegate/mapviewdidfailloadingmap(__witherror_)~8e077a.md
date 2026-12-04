---
title: "mapViewDidFailLoadingMap(_:withError:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewdidfailloadingmap(_:witherror:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewdidfailloadingmap(_:witherror:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewDidFailLoadingMap(_:withError:)

*Instance Method*

Tells the delegate that the specified view is unable to load the map data.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewDidFailLoadingMap(_ mapView: MKMapView, withError error: any Error)
```

## Parameters

- `mapView`: The map view that starts the load operation.
- `error`: The reason that the map view can’t load the map data.

## Discussion

The map view might call this method in situations where the device doesn’t have access to the network or is unable to load the map data for some reason. The map view may also call this method if a request for additional map tiles comes in while a previous request for tiles is pending. You can use this message to notify the user that the map data is unavailable.

## See Also

### Loading the map data

- [`mapViewWillStartLoadingMap(_:)`](mapviewwillstartloadingmap(__)~9a2014.md) — Tells the delegate that the specified map view is about to retrieve some map data.
- [`mapViewDidFinishLoadingMap(_:)`](mapviewdidfinishloadingmap(__)~fd0520.md) — Tells the delegate when the specified map view successfully loads the needed map data.
- [`mapViewWillStartRenderingMap(_:)`](mapviewwillstartrenderingmap(__)~7ca2d9.md) — Tells the delegate that the map view is about to start rendering some of its tiles.
- [`mapViewDidFinishRenderingMap(_:fullyRendered:)`](mapviewdidfinishrenderingmap(__fullyrendered_)~f97a33.md) — Tells the delegate when the map view finishes rendering all visible tiles.
