---
title: "initWithOverlay:"
path: /documentation/mapkit/mkoverlayview/initwithoverlay:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/initwithoverlay:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# initWithOverlay:

*Instance Method*

Initializes and returns the overlay view and associates it with the specified overlay object.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (instancetype) initWithOverlay:(id<MKOverlay>) overlay;
```

## Parameters

- `overlay`: The overlay object to use when drawing the overlay on the map. This object provides the data needed to draw the overlay’s shape. This object is retained by the overlay view.

## Return Value

An initialized overlay object.

## Discussion

Upon initialization, the frame of the overlay view is set to [`CGRectZero`](../../coregraphics/cgrectzero.md). The map view sets the size and position of the view at display time, and you should not change those values yourself.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)
