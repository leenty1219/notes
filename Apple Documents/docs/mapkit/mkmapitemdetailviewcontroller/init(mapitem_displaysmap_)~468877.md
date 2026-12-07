---
title: "init(mapItem:displaysMap:)"
path: /documentation/mapkit/mkmapitemdetailviewcontroller/init(mapitem:displaysmap:)
url: https://developer.apple.com/documentation/mapkit/mkmapitemdetailviewcontroller/init(mapitem:displaysmap:)
kind: init
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# init(mapItem:displaysMap:)

*Initializer*

Create a map item detail view controller

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
init(mapItem: MKMapItem?, displaysMap: Bool)
```

## Parameters

- `mapItem`: The map item to display, or `nil` to indicate the item is loading.
- `displaysMap`: Specify `true` to display an inline map with the place information. Specify `false` only if the application is already displaying a map view elsewhere.

## See Also

### Creating a map item detail view controller

- [`init(mapItem:)`](init(mapitem_)~51d1d9.md) — Create a map item detail view controller.
