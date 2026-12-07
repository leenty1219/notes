---
title: "registerStoreClass(_:forStoreType:)"
path: /documentation/coredata/nspersistentstorecoordinator/registerstoreclass(_:forstoretype:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/registerstoreclass(_:forstoretype:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# registerStoreClass(_:forStoreType:)

*Type Method*

Registers a persistent store subclass using the specified store type identifier.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func registerStoreClass(_ storeClass: AnyClass?, forStoreType storeType: String)
```

## Parameters

- `storeClass`: The `NSPersistentStore` subclass to use for the store of type `storeType`.
- `storeType`: A unique string that identifies a store type.

## Discussion

You must invoke this method before a custom subclass of [`NSPersistentStore`](../nspersistentstore.md) can be loaded into a persistent store coordinator.

You can pass `nil` for `storeClass` to unregister the store type.

## See Also

### Registering store types

- [`registerStoreClass(_:type:)`](registerstoreclass(__type_)~b85b74.md) — Registers a persistent store subclass using the specified store type.
- [`registeredStoreTypes`](registeredstoretypes.md) — The coordinator’s registered store types.
