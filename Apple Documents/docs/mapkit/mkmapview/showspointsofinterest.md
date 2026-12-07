---
title: "showsPointsOfInterest"
path: /documentation/mapkit/mkmapview/showspointsofinterest
url: https://developer.apple.com/documentation/mapkit/mkmapview/showspointsofinterest
kind: property
module: MapKit
platforms: "iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.2+ (deprecated 13.0)"
---

# showsPointsOfInterest

*Instance Property*

A Boolean value that indicates whether the map displays point-of-interest information.

**Availability:** iOS 7.0+ (deprecated 13.0), iPadOS 7.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.15), tvOS 9.2+ (deprecated 13.0)

```swift
var showsPointsOfInterest: Bool { get set }
```

## Discussion

When this property is set to [`true`](../../swift/true.md), the map displays icons and labels for restaurants, schools, and other relevant points of interest. The [`mapType`](maptype.md) property must be set to [`MKMapType.standard`](../mkmaptype/standard.md) or [`MKMapType.hybrid`](../mkmaptype/hybrid.md) for points of interest to be displayed.The default value of this property is [`true`](../../swift/true.md).

## See Also

### Properties

- [`filterType`](../mklocalsearchcompleter/filtertype-swift.property.md) — The filter options for the search results. *(deprecated)*
- [`pinColor`](../mkpinannotationview/pincolor.md) — The color of the pin head. *(deprecated)*
- [`showsPointsOfInterest`](../mkmapsnapshotter/options/showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`mapType`](../mkmapsnapshotter/options/maptype.md) — The map’s visual style. *(deprecated)*
