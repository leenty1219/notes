---
title: "registerStoreClass(_:type:)"
path: /documentation/coredata/nspersistentstorecoordinator/registerstoreclass(_:type:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/registerstoreclass(_:type:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# registerStoreClass(_:type:)

*Type Method*

Registers a persistent store subclass using the specified store type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
class func registerStoreClass(_ storeClass: AnyClass?, type: NSPersistentStore.StoreType)
```

## Parameters

- `storeClass`: A subclass of [`NSPersistentStore`](../nspersistentstore.md).
- `type`: The store type. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).

## Discussion

You must register the subclass before you load instances of it into the persistent store coordinator. To unregister a subclass for a specific store type, use `nil` for `storeClass`.

## See Also

### Registering store types

- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`registeredStoreTypes`](registeredstoretypes.md) — The coordinator’s registered store types.
