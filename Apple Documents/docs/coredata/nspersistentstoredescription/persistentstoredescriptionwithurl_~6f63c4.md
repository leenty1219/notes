---
title: "persistentStoreDescriptionWithURL:"
path: /documentation/coredata/nspersistentstoredescription/persistentstoredescriptionwithurl:
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription/persistentstoredescriptionwithurl:
kind: method
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# persistentStoreDescriptionWithURL:

*Type Method*

Initializes and returns a persistent store description with the given URL.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
+ (instancetype) persistentStoreDescriptionWithURL:(NSURL *) URL;
```

## Parameters

- `URL`: Location for the store.

## Return Value

Initialized [`NSPersistentStoreDescription`](../nspersistentstoredescription.md) configured with the given URL.

## Discussion

This method is a convenience for creating a new [`NSPersistentStoreDescription`](../nspersistentstoredescription.md) configured with a given URL.

## See Also

### Creating a Persistent Store Description

- [`init(url:)`](init(url_)-ko0l~af2d87.md) — Initializes the receiver with a URL for the store.
