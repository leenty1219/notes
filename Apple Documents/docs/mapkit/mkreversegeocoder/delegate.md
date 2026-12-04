---
title: "delegate"
path: /documentation/mapkit/mkreversegeocoder/delegate
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoder/delegate
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# delegate

*Instance Property*

The reverse geocoder’s delegate object.

**Availability:** iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property (nonatomic, weak) id<MKReverseGeocoderDelegate> delegate;
```

## Discussion

A reverse-geocoder object sends messages to its delegate regarding the successful (or unsuccessful) acquisition of placemark data. You must provide a delegate object to receive this data.

For more information about the [`MKReverseGeocoderDelegate`](../mkreversegeocoderdelegate.md) protocol, see [`MKReverseGeocoderDelegate`](../mkreversegeocoderdelegate.md).

## See Also

### Accessing Reverse Geocoder Attributes

- [`coordinate`](coordinate.md) — The coordinate whose placemark data you want to retrieve. *(deprecated)*
- [`placemark`](placemark.md) — The result of the reverse-geocoding operation. *(deprecated)*
