---
title: "database(with:)"
path: /documentation/cloudkit/ckcontainer/database(with:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/database(with:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# database(with:)

*Instance Method*

Returns the database with the specified scope.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func database(with databaseScope: CKDatabase.Scope) -> CKDatabase
```

## Parameters

- `databaseScope`: The database’s scope. See [`CKDatabase.Scope`](../ckdatabase/scope.md) for the available options.

## See Also

### Getting the Public and Private Databases

- [`privateCloudDatabase`](privateclouddatabase.md) — The user’s private database.
- [`publicCloudDatabase`](publicclouddatabase.md) — The app’s public database.
- [`sharedCloudDatabase`](sharedclouddatabase.md) — The database that contains shared data.
