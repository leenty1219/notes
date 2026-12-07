---
title: "identifierForNewStore(at:)"
path: /documentation/coredata/nsincrementalstore/identifierfornewstore(at:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/identifierfornewstore(at:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# identifierForNewStore(at:)

*Type Method*

Returns the identifier for the store at a given URL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func identifierForNewStore(at storeURL: URL) -> Any
```

## Parameters

- `storeURL`: The URL of a persistent store.

## Return Value

The identifier for the store at `storeURL`.

## See Also

### Accessing Metadata

- [`loadMetadata()`](loadmetadata().md) — Loads the metadata for the store.
