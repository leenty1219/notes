---
title: "removeUbiquitousContentAndPersistentStore(at:options:)"
path: /documentation/coredata/nspersistentstorecoordinator/removeubiquitouscontentandpersistentstore(at:options:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/removeubiquitouscontentandpersistentstore(at:options:)
kind: method
module: Core Data
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)"
---

# removeUbiquitousContentAndPersistentStore(at:options:)

*Type Method*

Deletes all ubiquitous content for all peers for the persistent store at a given URL and also delete the local store file.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.12), visionOS 1.0+ (deprecated 1.0)

```swift
class func removeUbiquitousContentAndPersistentStore(at storeURL: URL, options: [AnyHashable : Any]? = nil) throws
```

## Parameters

- `storeURL`: The URL of the store to delete.
- `options`: A dictionary containing the options normally passed to [`addPersistentStore(ofType:configurationName:at:options:)`](addpersistentstore(oftype_configurationname_at_options_)~486770.md).

## Discussion

Errors may be returned as a result of file I/O, iCloud network or iCloud account issues.

## See Also

### Deprecated type methods

- [`elementsDerived(fromExternalRecordAt:)`](elementsderived(fromexternalrecordat_)~15b5da.md) — Returns a dictionary containing the parsed elements derived from the Spotlight external record file that is specified by the given URL. *(deprecated)*
- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns a dictionary that contains the metadata stored in the persistent store at the specified location. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:)`](metadataforpersistentstore(oftype_at_)~244c1f.md) — Returns a dictionary containing the metadata stored in the persistent store at a given URL. *(deprecated)*
- [`metadataForPersistentStore(ofType:at:options:)`](metadataforpersistentstore(oftype_at_options_)~17741c.md) — Returns the metadata of a specific type of persistent store at the provided location. *(deprecated)*
- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:)`](setmetadata(__forpersistentstoreoftype_at_)~d38c6c.md) — Sets the metadata for a given store. *(deprecated)*
- [`setMetadata(_:forPersistentStoreOfType:at:options:)`](setmetadata(__forpersistentstoreoftype_at_options_)~78e999.md) — Updates the metadata of a specific type of persistent store at the provided location. *(deprecated)*
