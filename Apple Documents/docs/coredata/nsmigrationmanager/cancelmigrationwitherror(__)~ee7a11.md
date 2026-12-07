---
title: "cancelMigrationWithError(_:)"
path: /documentation/coredata/nsmigrationmanager/cancelmigrationwitherror(_:)
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/cancelmigrationwitherror(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# cancelMigrationWithError(_:)

*Instance Method*

Cancels the migration with a given error.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func cancelMigrationWithError(_ error: any Error)
```

## Parameters

- `error`: An error object that describes the reason why the migration is canceled.

## Discussion

You can invoke this method from anywhere in the migration process to abort the migration. Calling this method causes [`migrateStore(from:sourceType:options:with:toDestinationURL:destinationType:destinationOptions:)`](migratestore(from_sourcetype_options_with_todestinationurl_destinationtype_destinationoptions_)~59ac76.md) to abort the migration and return `error`—you should provide an appropriate error to indicate the reason for the cancellation.

## See Also

### Aborting a Migration

- [`reset()`](reset().md) — Resets the association tables for the migration.
