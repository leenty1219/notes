---
title: "CKSyncEngine.Event.didFetchChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/didfetchchanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/didfetchchanges(_:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.didFetchChanges(_:)

*Case*

The sync engine finished fetching changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case didFetchChanges(CKSyncEngine.Event.DidFetchChanges)
```

## See Also

### Remote database changes

- [`CKSyncEngine.Event.willFetchChanges(_:)`](willfetchchanges(__)~1c5e87.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.WillFetchChanges`](willfetchchanges.md) — The sync engine is about to fetch changes from the server.
- [`CKSyncEngine.Event.fetchedDatabaseChanges(_:)`](fetcheddatabasechanges(__)~f4fde7.md) — The sync engine has fetched new database changes from the server.
- [`CKSyncEngine.Event.FetchedDatabaseChanges`](fetcheddatabasechanges.md) — A type that provides information about fetched database changes.
- [`CKSyncEngine.Event.DidFetchChanges`](didfetchchanges.md) — A type that provides information about a finished database fetch.
