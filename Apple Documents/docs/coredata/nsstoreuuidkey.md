---
title: "NSStoreUUIDKey"
path: /documentation/coredata/nsstoreuuidkey
url: https://developer.apple.com/documentation/coredata/nsstoreuuidkey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSStoreUUIDKey

*Global Variable*

A key that provides the store’s UUID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSStoreUUIDKey: String
```

## Discussion

The store UUID is useful to identify stores through URI representations, but it is *not* guaranteed to be unique. The UUID generated for new stores is unique—users can freely copy files and thus the UUID stored inside—so if you track or reference stores explicitly you need to be aware of duplicate UUIDs and potentially override the UUID when a new store is added to the list of known stores in your application.

## See Also

### Managing a store’s metadata

- [`setMetadata(_:type:at:options:)`](nspersistentstorecoordinator/setmetadata(__type_at_options_)~b0e9a4.md) — Updates the metadata of a specific type of persistent store at the provided location.
- [`metadataForPersistentStore(type:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(type_at_options_)~995578.md) — Returns the metadata of a specific type of persistent store at the provided location.
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](nspersistentstorecoordinator/setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](nspersistentstorecoordinator/metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`metadata(for:)`](nspersistentstorecoordinator/metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.
- [`setMetadata(_:for:)`](nspersistentstorecoordinator/setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`NSStoreTypeKey`](nsstoretypekey.md) — A key that identifies the store type.
