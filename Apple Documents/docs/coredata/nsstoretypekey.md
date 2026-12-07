---
title: "NSStoreTypeKey"
path: /documentation/coredata/nsstoretypekey
url: https://developer.apple.com/documentation/coredata/nsstoretypekey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSStoreTypeKey

*Global Variable*

A key that identifies the store type.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSStoreTypeKey: String
```

## See Also

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](nspersistentstorecoordinator/setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](nspersistentstorecoordinator/setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](nspersistentstorecoordinator/metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`setMetadata(_:for:)`](nspersistentstorecoordinator/setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreUUIDKey`](nsstoreuuidkey.md) — A key that provides the store’s UUID.
