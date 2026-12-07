---
title: "init(mapItem:)"
path: /documentation/mapkit/mkmapitemannotation/init(mapitem:)
url: https://developer.apple.com/documentation/mapkit/mkmapitemannotation/init(mapitem:)
kind: init
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# init(mapItem:)

*Initializer*

Creates a map item annotation

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
init?(mapItem: MKMapItem)
```

## Parameters

- `mapItem`: The map item this annotation will represent

## Discussion

If the map item does not have valid coordinate data, the result will be nil.
