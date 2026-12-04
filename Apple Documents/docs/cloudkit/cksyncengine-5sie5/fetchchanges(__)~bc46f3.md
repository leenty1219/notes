---
title: "fetchChanges(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/fetchchanges(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/fetchchanges(_:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# fetchChanges(_:)

*Instance Method*

Fetches pending remote changes from the server.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final func fetchChanges(_ options: CKSyncEngine.FetchChangesOptions = .init()) async throws
```

## Parameters

- `options`: The options to use when fetching changes. For more information, see [`CKSyncEngine.FetchChangesOptions`](fetchchangesoptions.md).

## Discussion

Use this method to request the sync engine immediately fetches all pending remote changes before your app continues. This isn’t necessary in normal use, as the engine automatically syncs your app’s records. It is useful, however, in scenarios where you require more control over sync, such as pull-to-refresh or unit tests.

> **Note**
>
> [`fetchChanges(_:)`](fetchchanges(__)~bc46f3.md) returns only after your sync delegate finishes processing all related fetch events.

> **Throws**
>
> An error if the fetch operation fails. Common errors include network failures, authentication issues, or server-side problems.

## See Also

### Invoking manual sync operations

- [`CKSyncEngine.FetchChangesOptions`](fetchchangesoptions.md) — A set of options to use when fetching changes from the server.
- [`sendChanges(_:)`](sendchanges(__)~bacb21.md) — Sends pending local changes to the server.
- [`CKSyncEngine.SendChangesOptions`](sendchangesoptions.md) — A set of options to use when sending changes to the server.
