---
title: "NSStoreModelVersionIdentifiersKey"
path: /documentation/coredata/nsstoremodelversionidentifierskey
url: https://developer.apple.com/documentation/coredata/nsstoremodelversionidentifierskey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSStoreModelVersionIdentifiersKey

*Global Variable*

Key to represent the version identifiers for the model used to create the store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSStoreModelVersionIdentifiersKey: String
```

## Discussion

If you add your own annotations to a model’s version identifier (see [`versionIdentifiers`](nsmanagedobjectmodel/versionidentifiers.md)), they are stored in the persistent store’s metadata. You can use this key to retrieve the identifiers from the metadata dictionaries available from `NSPersistentStore` ([`metadata`](nspersistentstore/metadata.md)) and `NSPersistentStoreCoordinator` ([`metadata(for:)`](nspersistentstorecoordinator/metadata(for_)~7318ed.md) and related methods). The corresponding value is a Foundation collection (an `NSArray` or `NSSet` object).

## See Also

### Constants

- [`NSStoreModelVersionHashesKey`](nsstoremodelversionhasheskey.md) — Key to represent the version hash information for the model used to create the store.
- [`NSPersistentStoreOSCompatibility`](nspersistentstoreoscompatibility.md) — Key to represent the earliest version of the operation system that the persistent store supports.
