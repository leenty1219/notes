---
title: "reset()"
path: /documentation/coredata/nsmigrationmanager/reset()
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/reset()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# reset()

*Instance Method*

Resets the association tables for the migration.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func reset()
```

## Discussion

This method does not reset the source or destination contexts.

## See Also

### Aborting a Migration

- [`cancelMigrationWithError(_:)`](cancelmigrationwitherror(__)~ee7a11.md) — Cancels the migration with a given error.
