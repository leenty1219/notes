---
title: "refresh"
path: /documentation/coredata/nssnapshoteventtype/refresh
url: https://developer.apple.com/documentation/coredata/nssnapshoteventtype/refresh
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# refresh

*Type Property*

Specifies a change due to the managed object being refreshed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var refresh: NSSnapshotEventType { get }
```

## See Also

### Event Types

- [`undoInsertion`](undoinsertion.md) — Specifies a change due to undo from insertion.
- [`undoDeletion`](undodeletion.md) — Specifies a change due to undo from deletion.
- [`undoUpdate`](undoupdate.md) — Specifies a change due to a property-level undo.
- [`rollback`](rollback.md) — Specifies a change due to the managed object context being rolled back.
- [`mergePolicy`](mergepolicy.md) — Specifies a change due to conflict resolution during a save operation.
