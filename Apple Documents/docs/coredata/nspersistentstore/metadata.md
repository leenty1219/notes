---
title: "metadata"
path: /documentation/coredata/nspersistentstore/metadata
url: https://developer.apple.com/documentation/coredata/nspersistentstore/metadata
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# metadata

*Instance Property*

The metadata for the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var metadata: [String : Any]! { get set }
```

## Discussion

The dictionary must include the store type ([`NSStoreTypeKey`](../nsstoretypekey.md)) and UUID ([`NSStoreUUIDKey`](../nsstoreuuidkey.md)).

### Special Considerations

Subclasses must override this property to provide storage and persistence for the store metadata.

## See Also

### Managing Store Metadata

- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns the metadata from the persistent store at the given URL.
- [`setMetadata(_:forPersistentStoreAt:)`](setmetadata(__forpersistentstoreat_)~b5142a.md) — Sets the metadata for the store at a given URL.
- [`loadMetadata()`](loadmetadata().md) — Instructs the persistent store to load its metadata.
