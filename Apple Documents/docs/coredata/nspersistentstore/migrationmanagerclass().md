---
title: "migrationManagerClass()"
path: /documentation/coredata/nspersistentstore/migrationmanagerclass()
url: https://developer.apple.com/documentation/coredata/nspersistentstore/migrationmanagerclass()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# migrationManagerClass()

*Type Method*

Returns the migration manager class for this store class.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func migrationManagerClass() -> AnyClass
```

## Return Value

The `NSMigrationManager` class for this store class

## Discussion

In a subclass of `NSPersistentStore`, you can override this to provide a custom migration manager subclass (for example, to take advantage of store-specific functionality to improve migration performance).
