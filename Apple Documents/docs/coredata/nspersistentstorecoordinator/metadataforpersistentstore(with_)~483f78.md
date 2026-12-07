---
title: "metadataForPersistentStore(with:)"
path: /documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(with:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(with:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+ (deprecated 13.1)"
---

# metadataForPersistentStore(with:)

*Type Method*

Returns a dictionary that contains the metadata stored in the persistent store at the specified location.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+ (deprecated 13.1)

```swift
class func metadataForPersistentStore(with url: URL) throws -> [AnyHashable : Any]
```

## Parameters

- `url`: An URL object that specifies the location of a persistent store.

## Return Value

A dictionary containing the metadata for the persistent store at `url`. If no store is found, or there is a problem accessing its contents, returns `nil`. The keys guaranteed to be in this dictionary are `NSStoreTypeKey` and `NSStoreUUIDKey`.

## Discussion

This method allows you to access the metadata in a persistent store without initializing a Core Data stack.

## See Also

### Related Documentation

- [`setMetadata(_:for:)`](setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`metadata(for:)`](metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.

### Deprecated type methods

- [`elementsDerived(fromExternalRecordAt:)`](elementsderived(fromexternalrecordat_)~15b5da.md) — Returns a dictionary containing the parsed elements derived from the Spotlight external record file that is specified by the given URL. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`removeUbiquitousContentAndPersistentStore(at:options:)`](removeubiquitouscontentandpersistentstore(at_options_)~48398a.md) — Deletes all ubiquitous content for all peers for the persistent store at a given URL and also delete the local store file. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
