---
title: "annotations(in:)"
path: /documentation/mapkit/mkmapview/annotations(in:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/annotations(in:)
kind: method
module: MapKit
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# annotations(in:)

*Instance Method*

Returns the annotation objects within the specified map rectangle.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func annotations(in mapRect: MKMapRect) -> Set<AnyHashable>
```

## Parameters

- `mapRect`: The portion of the map that you want to search for annotations.

## Return Value

The set of annotation objects within `mapRect`.

## Discussion

This method offers a fast way to retrieve the annotation objects in a particular portion of the map. It’s much faster than doing a linear search of the objects in the [`annotations`](annotations.md) property yourself.

## See Also

### Annotating the map

- [`annotations`](annotations.md) — The annotations associated with the map view.
- [`addAnnotation(_:)`](addannotation(__)~991ce9.md) — Adds the specified annotation to the map view.
- [`addAnnotations(_:)`](addannotations(__)~aff8fd.md) — Adds an array of annotation objects to the map view.
- [`removeAnnotation(_:)`](removeannotation(__)~862d68.md) — Removes the specified annotation object from the map view.
- [`removeAnnotations(_:)`](removeannotations(__)~27e34d.md) — Removes an array of annotation objects from the map view.
