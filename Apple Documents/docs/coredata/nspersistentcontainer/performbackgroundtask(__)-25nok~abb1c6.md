---
title: "performBackgroundTask(_:)"
path: /documentation/coredata/nspersistentcontainer/performbackgroundtask(_:)-25nok
url: https://developer.apple.com/documentation/coredata/nspersistentcontainer/performbackgroundtask(_:)-25nok
kind: method
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# performBackgroundTask(_:)

*Instance Method*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func performBackgroundTask<T>(_ block: @escaping (NSManagedObjectContext) throws -> T) async rethrows -> T
```

## See Also

### Performing Background Tasks

- [`performBackgroundTask(_:)`](performbackgroundtask(__)-39sch~908ab7.md) — Executes a closure on a private queue using an ephemeral managed object context.
