---
title: "url(for:)"
path: /documentation/coredata/nspersistentstorecoordinator/url(for:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/url(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# url(for:)

*Instance Method*

Returns the location of the provided persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func url(for store: NSPersistentStore) -> URL
```

## Parameters

- `store`: A persistent store.

## Return Value

The URL for `store`.

## See Also

### Related Documentation

- [`persistentStores`](persistentstores.md) — The coordinator’s persistent stores.

### Managing a store’s location

- [`setURL(_:for:)`](seturl(__for_)~4986cd.md) — Changes the location of the specified persistent store.
- [`persistentStore(for:)`](persistentstore(for_)~367327.md) — Returns the persistent store for the specified file URL.
