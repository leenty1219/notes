---
title: "geometry"
path: /documentation/mapkit/mkgeojsonfeature/geometry
url: https://developer.apple.com/documentation/mapkit/mkgeojsonfeature/geometry
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# geometry

*Instance Property*

The shape or shapes associated with the GeoJSON feature.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var geometry: [any MKShape & MKGeoJSONObject] { get }
```

## See Also

### Feature properties

- [`identifier`](identifier.md) — An optional identifier the class returns as a string.
- [`properties`](properties.md) — Optional serialized JSON data that corresponds to the properties key.
