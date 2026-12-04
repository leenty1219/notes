---
title: "pinColor"
path: /documentation/mapkit/mkpinannotationview/pincolor
url: https://developer.apple.com/documentation/mapkit/mkpinannotationview/pincolor
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.11)"
---

# pinColor

*Instance Property*

The color of the pin head.

**Availability:** iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.11)

```swift
var pinColor: MKPinAnnotationColor { get set }
```

## Discussion

The Maps application uses different pin colors for different types of map annotations. Your own map annotation should use the available pin colors in the same way. For a description of when to use each type of pin, see the constants of [`MKPinAnnotationColor`](../mkpinannotationcolor.md).

## See Also

### Properties

- [`filterType`](../mklocalsearchcompleter/filtertype-swift.property.md) — The filter options for the search results. *(deprecated)*
- [`showsPointsOfInterest`](../mkmapview/showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`showsPointsOfInterest`](../mkmapsnapshotter/options/showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`mapType`](../mkmapsnapshotter/options/maptype.md) — The map’s visual style. *(deprecated)*
