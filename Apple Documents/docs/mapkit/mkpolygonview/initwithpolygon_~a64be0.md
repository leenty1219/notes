---
title: "initWithPolygon:"
path: /documentation/mapkit/mkpolygonview/initwithpolygon:
url: https://developer.apple.com/documentation/mapkit/mkpolygonview/initwithpolygon:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# initWithPolygon:

*Instance Method*

Initializes and returns a new overlay view using the specified polygon overlay object.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (instancetype) initWithPolygon:(MKPolygon *) polygon;
```

## Parameters

- `polygon`: The polygon overlay containing the information about the area to be drawn. This object must have at least three points defining the polygon in order for this view to draw the corresponding path.

## Return Value

A new polygon overlay view.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)
