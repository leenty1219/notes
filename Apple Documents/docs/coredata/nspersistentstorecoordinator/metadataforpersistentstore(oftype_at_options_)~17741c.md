---
title: "metadataForPersistentStore(ofType:at:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(oftype:at:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(oftype:at:options:)
kind: method
module: Core Data
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# metadataForPersistentStore(ofType:at:options:)

*Type Method*

Returns the metadata of a specific type of persistent store at the provided location.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func metadataForPersistentStore(ofType storeType: String, at url: URL, options: [AnyHashable : Any]? = nil) throws -> [String : Any]
```

## Parameters

- `storeType`: The type of the store. If `nil`, Core Data automatically attempts to determine the store class to use.
- `url`: The file URL of the store.
- `options`: A dictionary that contains options for the store.

## Return Value

A dictionary that contains, at a minimum, values for the [`NSStoreTypeKey`](../nsstoretypekey.md) and [`NSStoreUUIDKey`](../nsstoreuuidkey.md) keys.

## See Also

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`setMetadata(_:for:)`](setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreTypeKey`](../nsstoretypekey.md) — A key that identifies the store type.
- [`NSStoreUUIDKey`](../nsstoreuuidkey.md) — A key that provides the store’s UUID.
