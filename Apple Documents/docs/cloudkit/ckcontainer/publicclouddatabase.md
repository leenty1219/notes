---
title: "publicCloudDatabase"
path: /documentation/cloudkit/ckcontainer/publicclouddatabase
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/publicclouddatabase
kind: property
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# publicCloudDatabase

*Instance Property*

The app’s public database.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var publicCloudDatabase: CKDatabase { get }
```

## Discussion

This database is available regardless of whether the user’s device has an iCloud account. The contents of the public database are readable by all users of the app, and users have write access to the records, and other objects, they create. The public database’s contents are visible in the developer portal, where you can assign roles to users and restrict access as necessary.

Data in the public database counts toward your app’s iCloud storage quota.

## See Also

### Getting the Public and Private Databases

- [`privateCloudDatabase`](privateclouddatabase.md) — The user’s private database.
- [`sharedCloudDatabase`](sharedclouddatabase.md) — The database that contains shared data.
- [`database(with:)`](database(with_)~79d435.md) — Returns the database with the specified scope.
