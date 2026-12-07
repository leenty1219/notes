---
title: "usesStoreSpecificMigrationManager"
path: /documentation/coredata/nsmigrationmanager/usesstorespecificmigrationmanager
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/usesstorespecificmigrationmanager
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# usesStoreSpecificMigrationManager

*Instance Property*

A Boolean value that indicates whether the migration manager tries to use a store specific migration manager to perform the  migration.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var usesStoreSpecificMigrationManager: Bool { get set }
```

## Return Value

[`true`](../../swift/true.md) if the receiver uses a store-specific migration manager, otherwise [`false`](../../swift/false.md).

## Discussion

[`true`](../../swift/true.md) if the receiver uses a store-specific migration manager, otherwise [`false`](../../swift/false.md). The default value is [`true`](../../swift/true.md).

A store-specific migration manager class is not guaranteed to perform any of the migration manager delegate callbacks or update values for the observable properties.

## See Also

### Customizing the Manager

- [`userInfo`](userinfo.md) — The user info for the migration manager.
