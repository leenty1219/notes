---
title: "mapViewWillStartRenderingMap(_:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewwillstartrenderingmap(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewwillstartrenderingmap(_:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewWillStartRenderingMap(_:)

*Instance Method*

Tells the delegate that the map view is about to start rendering some of its tiles.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewWillStartRenderingMap(_ mapView: MKMapView)
```

## Parameters

- `mapView`: The map view that’s about to start rendering.

## Discussion

The map view calls this method when the map reveals one or more tiles that require rendering.

## See Also

### Loading the map data

- [`mapViewWillStartLoadingMap(_:)`](mapviewwillstartloadingmap(__)~9a2014.md) — Tells the delegate that the specified map view is about to retrieve some map data.
- [`mapViewDidFinishLoadingMap(_:)`](mapviewdidfinishloadingmap(__)~fd0520.md) — Tells the delegate when the specified map view successfully loads the needed map data.
- [`mapViewDidFailLoadingMap(_:withError:)`](mapviewdidfailloadingmap(__witherror_)~8e077a.md) — Tells the delegate that the specified view is unable to load the map data.
- [`mapViewDidFinishRenderingMap(_:fullyRendered:)`](mapviewdidfinishrenderingmap(__fullyrendered_)~f97a33.md) — Tells the delegate when the map view finishes rendering all visible tiles.
