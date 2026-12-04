---
title: "undoUpdate"
path: /documentation/coredata/nssnapshoteventtype/undoupdate
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/undoupdate
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# undoUpdate

*Type Property*

Specifies a change due to a property-level undo.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var undoUpdate: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoInsertion`](undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoDeletion`](undodeletion.md) — Specifies a change due to undo from deletion.
- [`rollback`](rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`refresh`](refresh.md) — Specifies a change due to the managed object being refreshed.
- [`mergePolicy`](mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.
