---
title: "backgroundLoadDidFailWithReason:"
path: /documentation/foundation/nsurlhandle/backgroundloaddidfailwithreason:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/backgroundloaddidfailwithreason:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# backgroundLoadDidFailWithReason:

*Instance Method*

Called when a background load fails.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) backgroundLoadDidFailWithReason:(NSString *) reason;
```

## Parameters

- `reason`: The status message indicating why the background load failed.

## Discussion

This method is provided mainly for subclasses that wish to take some action before passing along the failure notification to the URL client. This method should invoke `super`’s implementation before returning.

## See Also

### Loading resource data

- [`availableResourceData`](availableresourcedata.md) — Immediately returns the currently available resource data managed by the URL handle. *(deprecated)*
- [`beginLoadInBackground`](beginloadinbackground.md) — Called when a background load begins. *(deprecated)*
- [`cancelLoadInBackground`](cancelloadinbackground.md) — Called to cancel a load currently in progress. *(deprecated)*
- [`didLoadBytes:loadComplete:`](didloadbytes_loadcomplete_~70d78a.md) — Appends new data to the receiver’s resource data. *(deprecated)*
- [`endLoadInBackground`](endloadinbackground.md) — Halts any background loading. *(deprecated)*
- [`expectedResourceDataSize`](expectedresourcedatasize.md) — Returns the expected length of the resource data if it is provided by the server. *(deprecated)*
- [`failureReason`](failurereason.md) — Returns a string describing the reason a load failed. *(deprecated)*
- [`flushCachedData`](flushcacheddata.md) — Flushes any cached data for the URL served by this URL handle. *(deprecated)*
- [`loadInBackground`](loadinbackground.md) — Loads the receiver’s data in the background. *(deprecated)*
- [`loadInForeground`](loadinforeground.md) — Loads the receiver’s data synchronously. *(deprecated)*
- [`resourceData`](resourcedata.md) — Returns the resource data managed by the receiver, loading it if necessary. *(deprecated)*
- [`status`](status-c.method.md) — Returns the status of the receiver. *(deprecated)*
- [`NSURLHandle.Status`](status-swift.enum.md) — These following constants are defined by `NSURLHandle` and are returned by [`status`](status-c.method.md).
