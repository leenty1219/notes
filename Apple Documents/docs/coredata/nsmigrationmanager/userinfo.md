---
title: "userInfo"
path: /documentation/coredata/nsmigrationmanager/userinfo
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/userinfo
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The user info for the migration manager.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]? { get set }
```

## Discussion

You can use the user info dictionary to aid the customization of your migration process.

## See Also

### Customizing the Manager

- [`usesStoreSpecificMigrationManager`](usesstorespecificmigrationmanager.md) — A Boolean value that indicates whether the migration manager tries to use a store specific migration manager to perform the  migration.
