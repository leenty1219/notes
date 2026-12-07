---
title: "start"
path: /documentation/mapkit/mkreversegeocoder/start
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoder/start
kind: method
module: MapKit
platforms: "iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# start

*Instance Method*

Starts the reverse-geocoding process asynchronously.

**Availability:** iOS 3.0+ (deprecated 5.0), iPadOS 3.0+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) start;
```

## Discussion

You should call this method only once to begin the reverse-geocoding process. This method submits the coordinate value to the map server asynchronously and returns. Once the process is complete, the results are delivered to the associated delegate object.

## See Also

### Managing the Search

- [`querying`](querying.md) — A Boolean value indicating whether the receiver is in the middle of reverse-geocoding its coordinate. *(deprecated)*
- [`cancel`](cancel.md) — Cancels a pending reverse-geocoding request. *(deprecated)*
