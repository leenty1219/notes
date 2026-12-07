---
title: "reverseGeocoder:didFailWithError:"
path: /documentation/mapkit/mkreversegeocoderdelegate/reversegeocoder:didfailwitherror:
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoderdelegate/reversegeocoder:didfailwitherror:
kind: method
module: MapKit
platforms: "iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# reverseGeocoder:didFailWithError:

*Instance Method*

Tells the delegate that the specified reverse geocoder failed to obtain information about its coordinate.

**Availability:** iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) reverseGeocoder:(MKReverseGeocoder *) geocoder didFailWithError:(NSError *) error;
```

## Parameters

- `geocoder`: The reverse geocoder object that was unable to complete its request.
- `error`: An error object indicating the reason the request did not succeed.

## See Also

### Processing placemark searches

- [`reverseGeocoder:didFindPlacemark:`](reversegeocoder_didfindplacemark_~b46f4f.md) — Tells the delegate that a reverse geocoder successfully obtained placemark information for its coordinate. *(deprecated)*
