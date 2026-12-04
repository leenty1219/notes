---
title: "mapViewDidFinishRenderingMap(_:fullyRendered:)"
path: /documentation/mapkit/mkmapviewdelegate/mapviewdidfinishrenderingmap(_:fullyrendered:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapviewdidfinishrenderingmap(_:fullyrendered:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapViewDidFinishRenderingMap(_:fullyRendered:)

*Instance Method*

Tells the delegate when the map view finishes rendering all visible tiles.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapViewDidFinishRenderingMap(_ mapView: MKMapView, fullyRendered: Bool)
```

## Parameters

- `mapView`: The map view rendering its tiles.
- `fullyRendered`: This parameter is [`true`](../../swift/true.md) if the map view is able to render all tiles completely, or [`false`](../../swift/false.md) if errors prevent the map view from rendering all tiles.

## Discussion

This method lets you know when the map view finishes rendering all of the currently visible tiles to the best of its ability. The map view calls this method regardless of whether the view renders all tiles successfully. If there are errors loading one or more tiles that prevent the map view from rendering them, MapKit sets the `fullyRendered` parameter to [`false`](../../swift/false.md).

## See Also

### Loading the map data

- [`mapViewWillStartLoadingMap(_:)`](mapviewwillstartloadingmap(__)~9a2014.md) — Tells the delegate that the specified map view is about to retrieve some map data.
- [`mapViewDidFinishLoadingMap(_:)`](mapviewdidfinishloadingmap(__)~fd0520.md) — Tells the delegate when the specified map view successfully loads the needed map data.
- [`mapViewDidFailLoadingMap(_:withError:)`](mapviewdidfailloadingmap(__witherror_)~8e077a.md) — Tells the delegate that the specified view is unable to load the map data.
- [`mapViewWillStartRenderingMap(_:)`](mapviewwillstartrenderingmap(__)~7ca2d9.md) — Tells the delegate that the map view is about to start rendering some of its tiles.
