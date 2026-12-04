---
title: "metadata(for:)"
path: /documentation/coredata/nspersistentstorecoordinator/metadata(for:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/metadata(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# metadata(for:)

*Instance Method*

Returns the metadata of the specified persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func metadata(for store: NSPersistentStore) -> [String : Any]
```

## Parameters

- `store`: A persistent store.

## Return Value

A dictionary that contains the metadata currently stored or to-be-stored in `store`.

## See Also

### Related Documentation

- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`setMetadata(_:for:)`](setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreTypeKey`](../nsstoretypekey.md) — A key that identifies the store type.
- [`NSStoreUUIDKey`](../nsstoreuuidkey.md) — A key that provides the store’s UUID.
