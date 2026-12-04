---
title: "sendChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/sendchanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/sendchanges(_:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# sendChanges(_:)

*Instance Method*

Sends pending local changes to the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final func sendChanges(_ options: CKSyncEngine.SendChangesOptions = .init()) async throws
```

## Parameters

- `options`: The options to use when sending changes. For more information, see [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md).

## Discussion

Use this method to request the sync engine sends all pending local changes to the server before your app continues. This isn’t necessary in normal use, as the engine automatically syncs your app’s records. It is useful, however, in scenarios where you require greater control over sync, such as a “Backup now” button or unit tests.

> **Note**
>
> [`sendChanges(_:)`](sendchanges(__)~bacb21.md) returns only after your sync delegate finishes processing all related send events.

> **Throws**
>
> An error if the send operation fails. Common errors include network failures, authentication issues, conflicts, or server-side problems.

## See Also

### Invoking manual sync operations

- [`fetchChanges(_:)`](fetchchanges(__)~bc46f3.md) — Fetches pending remote changes from the server.
- [`CKSyncEngine.FetchChangesOptions`](fetchchangesoptions.md) — A set of options to use when fetching changes from the server.
- [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md) — A set of options to use when sending changes to the server.
