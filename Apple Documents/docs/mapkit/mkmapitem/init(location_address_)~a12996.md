---
title: "init(location:address:)"
path: /documentation/mapkit/mkmapitem/init(location:address:)
url: https://developer.apple.com/documentation/mapkit/mkmapitem/init(location:address:)
kind: init
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(location:address:)

*Initializer*

Creates and returns a map item object using the specified location and address objects.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(location: CLLocation, address: MKAddress?)
```

## Parameters

- `location`: A [`CLLocation`](../../corelocation/cllocation.md).
- `address`: An [`MKAddress`](../mkaddress.md).

## Return Value

An initialized map item object.

## Discussion

Use this method to create a map item for a specific location. Don’t use it to create a map item representing the current location of someone’s device, instead use the ```MKMapItem/forCurrentLocation()`` method.
