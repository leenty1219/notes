---
title: "setURL(_:for:)"
path: /documentation/coredata/nspersistentstorecoordinator/seturl(_:for:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/seturl(_:for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setURL(_:for:)

*Instance Method*

Changes the location of the specified persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setURL(_ url: URL, for store: NSPersistentStore) -> Bool
```

## Parameters

- `url`: The new location for `store`.
- `store`: A persistent store associated with the receiver.

## Return Value

[`true`](../../swift/true.md) if the store was relocated, otherwise [`false`](../../swift/false.md).

## Discussion

For atomic stores, this method alters the location to which the next save operation will write the file; for non-atomic stores, invoking this method will relinquish the existing connection and create a new one at the specified URL. (For non-atomic stores, a store must already exist at the destination URL; a new store will not be created.)

## See Also

### Managing a store’s location

- [`persistentStore(for:)`](persistentstore(for_)~367327.md) — Returns the persistent store for the specified file URL.
- [`url(for:)`](url(for_)~e19d47.md) — Returns the location of the provided persistent store.
