---
title: "setMetadata(_:forPersistentStoreAt:)"
path: /documentation/coredata/nspersistentstore/setmetadata(_:forpersistentstoreat:)
url: https://developer.apple.com/documentation/coredata/nspersistentstore/setmetadata(_:forpersistentstoreat:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setMetadata(_:forPersistentStoreAt:)

*Type Method*

Sets the metadata for the store at a given URL.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func setMetadata(_ metadata: [String : Any]?, forPersistentStoreAt url: URL) throws
```

## Parameters

- `metadata`: The metadata for the store at `url`.
- `url`: The location of the store.

## Discussion

Subclasses must override this method to set metadata appropriately.

## See Also

### Managing Store Metadata

- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns the metadata from the persistent store at the given URL.
- [`loadMetadata()`](loadmetadata().md) — Instructs the persistent store to load its metadata.
- [`metadata`](metadata.md) — The metadata for the persistent store.
