---
title: "mergePolicy"
path: /documentation/coredata/nssnapshoteventtype/mergepolicy
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/mergepolicy
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# mergePolicy

*Type Property*

Specifies a change due to conflict resolution during a save operation.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var mergePolicy: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoInsertion`](undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoDeletion`](undodeletion.md) — Specifies a change due to undo from deletion.
- [`undoUpdate`](undoupdate.md) — Specifies a change due to a property-level undo.
- [`rollback`](rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`refresh`](refresh.md) — Specifies a change due to the managed object being refreshed.
