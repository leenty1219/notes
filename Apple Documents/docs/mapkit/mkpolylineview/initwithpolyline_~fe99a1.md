---
title: "initWithPolyline:"
path: /documentation/mapkit/mkpolylineview/initwithpolyline:
url: https://developer.apple.com/documentation/mapkit/mkpolylineview/initwithpolyline:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# initWithPolyline:

*Instance Method*

Initializes and returns a new overlay view using the specified polyline overlay object

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (instancetype) initWithPolyline:(MKPolyline *) polyline;
```

## Parameters

- `polyline`: The polyline overlay object containing the information about the path to be stroked. This object must have at least two points defined in order for this view to draw the corresponding path.

## Return Value

A new polyline overlay view.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)
