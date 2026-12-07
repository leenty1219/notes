---
title: "metadataForPersistentStore(ofType:at:)"
path: /documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(oftype:at:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/metadataforpersistentstore(oftype:at:)
kind: method
module: Core Data
platforms: "iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# metadataForPersistentStore(ofType:at:)

*Type Method*

Returns a dictionary containing the metadata stored in the persistent store at a given URL.

**Availability:** iOS 3.0+ (deprecated 9.0), iPadOS 3.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func metadataForPersistentStore(ofType storeType: String?, at url: URL) throws -> [String : Any]
```

## Parameters

- `storeType`: The type of the store at `url`. If this value is `nil`, Core Data determines which store class should be used to get or set the store file’s metadata by inspecting the file contents.
- `url`: The location of a persistent store.

## Return Value

A dictionary containing the metadata stored in the persistent store at `url`, or `nil` if the store cannot be opened or if there is a problem accessing its contents.

## Discussion

The keys guaranteed to be in this dictionary are [`NSStoreTypeKey`](../nsstoretypekey.md) and [`NSStoreUUIDKey`](../nsstoreuuidkey.md).

## Discussion

You can use this method to retrieve the metadata from a store without the overhead of creating a Core Data stack.

## See Also

### Related Documentation

- [`setMetadata(_:for:)`](setmetadata(__for_)~d0c2db.md) — Updates the metadata for the specified persistent store.
- [`metadata(for:)`](metadata(for_)~7318ed.md) — Returns the metadata of the specified persistent store.

### Deprecated type methods

- [`elementsDerived(fromExternalRecordAt:)`](elementsderived(fromexternalrecordat_)~15b5da.md) — Returns a dictionary containing the parsed elements derived from the Spotlight external record file that is specified by the given URL. *(deprecated)*
- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns a dictionary that contains the metadata stored in the persistent store at the specified location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`removeUbiquitousContentAndPersistentStore(at:options:)`](removeubiquitouscontentandpersistentstore(at_options_)~48398a.md) — Deletes all ubiquitous content for all peers for the persistent store at a given URL and also delete the local store file. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
