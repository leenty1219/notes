---
title: "reverseGeocoder:didFindPlacemark:"
path: /documentation/mapkit/mkreversegeocoderdelegate/reversegeocoder:didfindplacemark:
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoderdelegate/reversegeocoder:didfindplacemark:
kind: method
module: MapKit
platforms: "iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# reverseGeocoder:didFindPlacemark:

*Instance Method*

Tells the delegate that a reverse geocoder successfully obtained placemark information for its coordinate.

**Availability:** iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) reverseGeocoder:(MKReverseGeocoder *) geocoder didFindPlacemark:(MKPlacemark *) placemark;
```

## Parameters

- `geocoder`: The reverse geocoder object that completed its request successfully.
- `placemark`: The object containing the placemark data.

## Discussion

You can get the map coordinate for the associated request from either the reverse geocoder object or from the placemark object, which itself supports the [`MKAnnotation`](../mkannotation.md) protocol.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Processing placemark searches

- [`reverseGeocoder:didFailWithError:`](reversegeocoder_didfailwitherror_~1803e5.md) — Tells the delegate that the specified reverse geocoder failed to obtain information about its coordinate. *(deprecated)*
