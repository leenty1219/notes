---
title: "undoInsertion"
path: /documentation/coredata/nssnapshoteventtype/undoinsertion
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/undoinsertion
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# undoInsertion

*Type Property*

Specifies a change due to undo from insertion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var undoInsertion: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoDeletion`](undodeletion.md) — Specifies a change due to undo from deletion.
- [`undoUpdate`](undoupdate.md) — Specifies a change due to a property-level undo.
- [`rollback`](rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`refresh`](refresh.md) — Specifies a change due to the managed object being refreshed.
- [`mergePolicy`](mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.
