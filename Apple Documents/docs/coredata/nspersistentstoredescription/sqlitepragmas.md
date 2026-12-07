---
title: "sqlitePragmas"
path: /documentation/coredata/nspersistentstoredescription/sqlitepragmas
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription/sqlitepragmas
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# sqlitePragmas

*Instance Property*

The SQLite pragmas set for the associated persistent store. (read-only)

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var sqlitePragmas: [String : NSObject] { get }
```

## Discussion

This property contains all of the pragmas set on the associated persistent store. This property is only relevant when the [`type`](type.md) is set to [`NSSQLiteStoreType`](../nssqlitestoretype.md).

## See Also

### Accessing the Configuration Options

- [`options`](options.md) — A dictionary representation of the options set on the associated persistent store.
