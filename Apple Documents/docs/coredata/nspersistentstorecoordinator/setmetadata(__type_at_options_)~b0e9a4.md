---
title: "setMetadata(_:type:at:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/setmetadata(_:type:at:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/setmetadata(_:type:at:options:)
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# setMetadata(_:type:at:options:)

*Type Method*

Updates the metadata of a specific type of persistent store at the provided location.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
class func setMetadata(_ metadata: [String : Any]?, type storeType: NSPersistentStore.StoreType, at storeURL: URL, options: [AnyHashable : Any]? = nil) throws
```

## Parameters

- `metadata`: A dictionary that contains the metadata to associate with the store.
- `storeType`: The store type. For possible values, see [`NSPersistentStore.StoreType`](../nspersistentstore/storetype.md).
- `storeURL`: The store’s location.
- `options`: A dictionary containing key-value pairs that specify store behavior and characteristics. For more information, see [Store options](../store-options.md).

## See Also

### Managing a store’s metadata

- [`metadataForPersistentStore(type:at:options:)`](metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`setMetadata(_:for:)`](setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreTypeKey`](../nsstoretypekey.md) — A key that identifies the store type.
- [`NSStoreUUIDKey`](../nsstoreuuidkey.md) — A key that provides the store’s UUID.
