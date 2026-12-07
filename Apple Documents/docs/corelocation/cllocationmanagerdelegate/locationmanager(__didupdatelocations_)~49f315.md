---
title: "locationManager(_:didUpdateLocations:)"
path: /documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didupdatelocations:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanagerdelegate/locationmanager(_:didupdatelocations:)
kind: method
module: Core Location
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# locationManager(_:didUpdateLocations:)

*Instance Method*

Tells the delegate that new location data is available.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation])
```

## Parameters

- `manager`: The location manager object that generated the update event.
- `locations`: An array of [`CLLocation`](../cllocation.md) objects containing the location data. This array always contains at least one object representing the current location. If updates were deferred or if multiple locations arrived before they could be delivered, the array may contain additional entries. The objects in the array are organized in the order in which they occurred. Therefore, the most recent location update is at the end of the array.

## Discussion

Implementation of this method is optional but recommended.

## Topics

### Related documentation

- [`MapKit`](../../mapkit.md) — Display map or satellite imagery within your app, call out points of interest, and determine placemark information for map coordinates.
- [`MapKit JS`](../../mapkitjs.md) — Embed interactive Apple Maps on your website, annotate points of interest, and perform georelated searches.

## See Also

### Receiving location updates

- [`locationManager(_:didUpdateTo:from:)`](locationmanager(__didupdateto_from_)~4d4352.md) — Tells the delegate that a new location value is available. *(deprecated)*
- [`locationManager(_:didFinishDeferredUpdatesWithError:)`](locationmanager(__didfinishdeferredupdateswitherror_)~44a25d.md) — Tells the delegate that updates will no longer be deferred.
