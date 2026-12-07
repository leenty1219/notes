---
title: "NSPersistentHistoryTrackingKey"
path: /documentation/coredata/nspersistenthistorytrackingkey
url: https://developer.apple.com/documentation/coredata/nspersistenthistorytrackingkey
kind: var
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryTrackingKey

*Global Variable*

The key you use to enable persistent history tracking.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
let NSPersistentHistoryTrackingKey: String
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## Discussion

Persistent history tracking is off by default.

## See Also

### Maintaining a record of changes

- [`currentPersistentHistoryToken(fromStores:)`](nspersistentstorecoordinator/currentpersistenthistorytoken(fromstores_)~b929d5.md) — Returns a single persistent history token representing all of the specified stores.
