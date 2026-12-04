---
title: "metadataForPersistentStore(with:)"
path: /documentation/coredata/nspersistentstore/metadataforpersistentstore(with:)
url: https://developer.apple.com/documentation/coredata/nspersistentstore/metadataforpersistentstore(with:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# metadataForPersistentStore(with:)

*Type Method*

Returns the metadata from the persistent store at the given URL.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func metadataForPersistentStore(with url: URL) throws -> [String : Any]
```

## Parameters

- `url`: The location of the store.

## Return Value

The metadata from the persistent store at `url`. Returns `nil` if there is an error.

## Discussion

Subclasses must override this method.

## See Also

### Managing Store Metadata

- [`setMetadata(_:forPersistentStoreAt:)`](setmetadata(__forpersistentstoreat_)~b5142a.md) — Sets the metadata for the store at a given URL.
- [`loadMetadata()`](loadmetadata().md) — Instructs the persistent store to load its metadata.
- [`metadata`](metadata.md) — The metadata for the persistent store.
