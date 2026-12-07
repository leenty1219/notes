---
title: "affectedStores"
path: /documentation/coredata/nspersistentstorerequest/affectedstores
url: https://developer.apple.com/documentation/coredata/nspersistentstorerequest/affectedstores
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# affectedStores

*Instance Property*

The stores the request should be sent to.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var affectedStores: [NSPersistentStore]? { get set }
```

## Discussion

The array contains instances of [`NSPersistentStore`](../nspersistentstore.md).

## See Also

### Related Documentation

- [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)

### Configuring a Request

- [`requestType`](requesttype.md) — The type of the fetch request.
- [`NSPersistentStoreRequestType`](../nspersistentstorerequesttype.md) — Constants that specify the types of fetch requests.
