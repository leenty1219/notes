---
title: "identifier"
path: /documentation/mapkit/mkgeojsonfeature/identifier
url: https://developer.apple.com/documentation/mapkit/mkgeojsonfeature/identifier
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# identifier

*Instance Property*

An optional identifier the class returns as a string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var identifier: String? { get }
```

## Discussion

Note that the GeoJSON specification states that the identifier can be a number or a string. However, this [`identifier`](identifier.md) returns as a string.

## See Also

### Feature properties

- [`geometry`](geometry.md) — The shape or shapes associated with the GeoJSON feature.
- [`properties`](properties.md) — Optional serialized JSON data that corresponds to the properties key.
