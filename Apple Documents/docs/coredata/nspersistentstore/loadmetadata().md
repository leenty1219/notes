---
title: "loadMetadata()"
path: /documentation/coredata/nspersistentstore/loadmetadata()
url: https://developer.apple.com/documentation/coredata/nspersistentstore/loadmetadata()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# loadMetadata()

*Instance Method*

Instructs the persistent store to load its metadata.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func loadMetadata() throws
```

## Discussion

There is no way to return an error if the store is invalid.

## See Also

### Managing Store Metadata

- [`metadataForPersistentStore(with:)`](metadataforpersistentstore(with_)~483f78.md) — Returns the metadata from the persistent store at the given URL.
- [`setMetadata(_:forPersistentStoreAt:)`](setmetadata(__forpersistentstoreat_)~b5142a.md) — Sets the metadata for the store at a given URL.
- [`metadata`](metadata.md) — The metadata for the persistent store.
