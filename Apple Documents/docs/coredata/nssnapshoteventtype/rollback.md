---
title: "rollback"
path: /documentation/coredata/nssnapshoteventtype/rollback
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/rollback
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# rollback

*Type Property*

Specifies a change due to the managed object context being rolled back.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var rollback: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoInsertion`](undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoDeletion`](undodeletion.md) — Specifies a change due to undo from deletion.
- [`undoUpdate`](undoupdate.md) — Specifies a change due to a property-level undo.
- [`refresh`](refresh.md) — Specifies a change due to the managed object being refreshed.
- [`mergePolicy`](mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.
