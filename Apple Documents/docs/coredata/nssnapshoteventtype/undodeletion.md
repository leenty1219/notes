---
title: "undoDeletion"
path: /documentation/coredata/nssnapshoteventtype/undodeletion
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/undodeletion
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# undoDeletion

*Type Property*

Specifies a change due to undo from deletion.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var undoDeletion: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoInsertion`](undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoUpdate`](undoupdate.md) — Specifies a change due to a property-level undo.
- [`rollback`](rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`refresh`](refresh.md) — Specifies a change due to the managed object being refreshed.
- [`mergePolicy`](mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.
