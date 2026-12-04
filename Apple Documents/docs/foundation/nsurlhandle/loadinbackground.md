---
title: "loadInBackground"
path: /documentation/foundation/nsurlhandle/loadinbackground
url: https://developer.apple.com/documentation/foundation/nsurlhandle/loadinbackground
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# loadInBackground

*Instance Method*

Loads the receiver’s data in the background.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) loadInBackground;
```

## Discussion

Each subclass determines its own loading policy. Clients should not assume that multiple background loads can proceed simultaneously. For example, a subclass may maintain only one thread for background loading, so only one background loading operation can be in progress at a time. If multiple background loads are requested, the later requests will wait in a queue until earlier requests are handled.

## See Also

### Loading resource data

- [`availableResourceData`](availableresourcedata.md) — Immediately returns the currently available resource data managed by the URL handle. *(deprecated)*
- [`backgroundLoadDidFailWithReason:`](backgroundloaddidfailwithreason_~e4c8f2.md) — Called when a background load fails. *(deprecated)*
- [`beginLoadInBackground`](beginloadinbackground.md) — Called when a background load begins. *(deprecated)*
- [`cancelLoadInBackground`](cancelloadinbackground.md) — Called to cancel a load currently in progress. *(deprecated)*
- [`didLoadBytes:loadComplete:`](didloadbytes_loadcomplete_~70d78a.md) — Appends new data to the receiver’s resource data. *(deprecated)*
- [`endLoadInBackground`](endloadinbackground.md) — Halts any background loading. *(deprecated)*
- [`expectedResourceDataSize`](expectedresourcedatasize.md) — Returns the expected length of the resource data if it is provided by the server. *(deprecated)*
- [`failureReason`](failurereason.md) — Returns a string describing the reason a load failed. *(deprecated)*
- [`flushCachedData`](flushcacheddata.md) — Flushes any cached data for the URL served by this URL handle. *(deprecated)*
- [`loadInForeground`](loadinforeground.md) — Loads the receiver’s data synchronously. *(deprecated)*
- [`resourceData`](resourcedata.md) — Returns the resource data managed by the receiver, loading it if necessary. *(deprecated)*
- [`status`](status-c.method.md) — Returns the status of the receiver. *(deprecated)*
- [`NSURLHandle.Status`](status-swift.enum.md) — These following constants are defined by `NSURLHandle` and are returned by [`status`](status-c.method.md).
