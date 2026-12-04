---
title: "querying"
path: /documentation/mapkit/mkreversegeocoder/querying
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoder/querying
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# querying

*Instance Property*

A Boolean value indicating whether the receiver is in the middle of reverse-geocoding its coordinate.

**Availability:** iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property (nonatomic, readonly, getter=isQuerying) BOOL querying;
```

## Discussion

This property contains YES if the process is ongoing or NO if the process is done or has not yet been initiated.

## See Also

### Managing the Search

- [`start`](start.md) — Starts the reverse-geocoding process asynchronously. *(deprecated)*
- [`cancel`](cancel.md) — Cancels a pending reverse-geocoding request. *(deprecated)*
