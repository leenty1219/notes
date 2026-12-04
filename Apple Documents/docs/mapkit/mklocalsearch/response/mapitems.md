---
title: "mapItems"
path: /documentation/mapkit/mklocalsearch/response/mapitems
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/response/mapitems
kind: property
module: MapKit
platforms: "iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# mapItems

*Instance Property*

An array of map items representing the search results.

**Availability:** iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var mapItems: [MKMapItem] { get }
```

## Discussion

This property contains an array of [`MKMapItem`](../../mkmapitem.md) objects, each of which represents a returned search result. You can use these objects to retrieve information about the search result, such as the name of the point of interest, the address, the geographic location, and so on.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Getting the search results

- [`boundingRegion`](boundingregion.md) — The map region that encloses the returned search results.
