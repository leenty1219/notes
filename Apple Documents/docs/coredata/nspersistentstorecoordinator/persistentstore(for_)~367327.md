---
title: "persistentStore(for:)"
path: /documentation/coredata/nspersistentstorecoordinator/persistentstore(for:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/persistentstore(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# persistentStore(for:)

*Instance Method*

Returns the persistent store for the specified file URL.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func persistentStore(for URL: URL) -> NSPersistentStore?
```

## Parameters

- `URL`: An URL object that specifies the location of a persistent store.

## Return Value

The persistent store at the location specified by `URL`.

## See Also

### Managing a store’s location

- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Changes the location of the specified persistent store.
- [`url(for:)`](url(for_)~e19d47.md) — Returns the location of the provided persistent store.
