---
title: "failedZoneSaves"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentdatabasechanges/failedzonesaves
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentdatabasechanges/failedzonesaves
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# failedZoneSaves

*Instance Property*

The record zones that CloudKit is unable to modify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
let failedZoneSaves: [CKSyncEngine.Event.SentDatabaseChanges.FailedZoneSave]
```

## See Also

### Accessing failed changes

- [`failedZoneDeletes`](failedzonedeletes.md) — The unique identifiers of the record zones CloudKit is unable to delete, and the reasons why.
- [`CKSyncEngine.Event.SentDatabaseChanges.FailedZoneSave`](failedzonesave.md) — A type that describes an unsuccessful attempt to modify a single record zone.
