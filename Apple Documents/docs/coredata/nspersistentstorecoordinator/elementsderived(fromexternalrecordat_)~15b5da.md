---
title: "elementsDerived(fromExternalRecordAt:)"
path: /documentation/coredata/nspersistentstorecoordinator/elementsderived(fromexternalrecordat:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/elementsderived(fromexternalrecordat:)
kind: method
module: Core Data
platforms: "macOS 10.6+ (deprecated 10.13)"
---

# elementsDerived(fromExternalRecordAt:)

*Type Method*

Returns a dictionary containing the parsed elements derived from the Spotlight external record file that is specified by the given URL.

**Availability:** macOS 10.6+ (deprecated 10.13)

```swift
class func elementsDerived(fromExternalRecordAt fileURL: URL) -> [AnyHashable : Any]
```

## Parameters

- `fileURL`: A file URL specifying the location of a Spotlight external record file.

## Return Value

A dictionary containing the parsed elements derived from the Spotlight support file specified by `fileURL`.

## Discussion

Dictionary keys and the corresponding values are described in [Spotlight record keys](../spotlight-record-keys.md).

## See Also

### Deprecated type methods

- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns a dictionary that contains the metadata stored in the persistent store at the specified location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`removeUbiquitousContentAndPersistentStore(at:options:)`](removeubiquitouscontentandpersistentstore(at_options_)~48398a.md) — Deletes all ubiquitous content for all peers for the persistent store at a given URL and also delete the local store file. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
