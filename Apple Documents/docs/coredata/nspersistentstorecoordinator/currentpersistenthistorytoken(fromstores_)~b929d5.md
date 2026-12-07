---
title: "currentPersistentHistoryToken(fromStores:)"
path: /documentation/coredata/nspersistentstorecoordinator/currentpersistenthistorytoken(fromstores:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/currentpersistenthistorytoken(fromstores:)
kind: method
module: Core Data
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# currentPersistentHistoryToken(fromStores:)

*Instance Method*

Returns a single persistent history token representing all of the specified stores.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func currentPersistentHistoryToken(fromStores stores: [Any]?) -> NSPersistentHistoryToken?
```

## Parameters

- `stores`: The persistent stores of interest.

## Return Value

A persistent history token, or `nil` if the coordinator can’t create one.

## Discussion

If you specify `nil` or provide an empty array, the coordinator attempts to create a token for all of its registered stores.

## See Also

### Maintaining a record of changes

- [`NSPersistentHistoryTrackingKey`](../nspersistenthistorytrackingkey.md) — The key you use to enable persistent history tracking.
