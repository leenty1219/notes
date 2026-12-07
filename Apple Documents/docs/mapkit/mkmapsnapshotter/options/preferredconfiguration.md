---
title: "preferredConfiguration"
path: /documentation/mapkit/mkmapsnapshotter/options/preferredconfiguration
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/options/preferredconfiguration
kind: property
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# preferredConfiguration

*Instance Property*

The map configuration style to use for snapshots.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@NSCopying var preferredConfiguration: MKMapConfiguration { get set }
```

## Discussion

Set this property to one of the [`MKMapConfiguration`](../../mkmapconfiguration.md) subclasses to configure the map style to use when making map snapshots.

## See Also

### Configuring the map data

- [`mapType`](maptype.md) — The map’s visual style. *(deprecated)*
- [`showsBuildings`](showsbuildings.md) — A Boolean that indicates whether the map displays extruded building information. *(deprecated)*
- [`pointOfInterestFilter`](pointofinterestfilter.md) — The filter to use for determining the points of interest that appear in the snapshot. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
