---
title: "CKSyncEngine.Event.willFetchRecordZoneChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/willfetchrecordzonechanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/willfetchrecordzonechanges(_:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.willFetchRecordZoneChanges(_:)

*Case*

The sync engine is about to fetch record zone changes from the server for a specific zone.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case willFetchRecordZoneChanges(CKSyncEngine.Event.WillFetchRecordZoneChanges)
```

## See Also

### Remote record zone changes

- [`CKSyncEngine.Event.WillFetchRecordZoneChanges`](willfetchrecordzonechanges.md) — A type that provides information about an imminent fetch of changes in a record zone.
- [`CKSyncEngine.Event.fetchedRecordZoneChanges(_:)`](fetchedrecordzonechanges(__)~74ee7f.md) — The sync engine fetched new record zone changes from the server.
- [`CKSyncEngine.Event.FetchedRecordZoneChanges`](fetchedrecordzonechanges.md) — A type that provides information about fetched record zone changes.
- [`CKSyncEngine.Event.didFetchRecordZoneChanges(_:)`](didfetchrecordzonechanges(__)~2f4c8b.md) — The sync engine has completed fetching record zone changes from the server for a specific zone.
- [`CKSyncEngine.Event.DidFetchRecordZoneChanges`](didfetchrecordzonechanges.md) — A type that provides information about a finished record zone fetch.
