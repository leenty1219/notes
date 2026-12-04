---
title: "setMetadata(_:for:)"
path: /documentation/coredata/nspersistentstorecoordinator/setmetadata(_:for:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/setmetadata(_:for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setMetadata(_:for:)

*Instance Method*

Updates the metadata for the specified persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setMetadata(_ metadata: [String : Any]?, for store: NSPersistentStore)
```

## Parameters

- `metadata`: A dictionary containing metadata for the store.
- `store`: A persistent store.

## Discussion

The store type and UUID (`NSStoreTypeKey` and `NSStoreUUIDKey`) are always added automatically, however `NSStoreUUIDKey` is only added if it is not set manually as part of the dictionary argument.

> **Important**
>
>  Setting the metadata for a store does not change the information on disk until the store is actually saved.

## See Also

### Related Documentation

- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`NSStoreTypeKey`](../nsstoretypekey.md) — A key that identifies the store type.
- [`NSStoreUUIDKey`](../nsstoreuuidkey.md) — A key that provides the store’s UUID.
