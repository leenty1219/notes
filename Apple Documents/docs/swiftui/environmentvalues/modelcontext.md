---
title: "modelContext"
path: /documentation/swiftui/environmentvalues/modelcontext
url: https://developer.apple.com/documentation/swiftui/environmentvalues/modelcontext
kind: property
module: SwiftData
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+"
---

# modelContext

*Instance Property*

The SwiftData model context that will be used for queries and other model operations within this environment.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+

```swift
var modelContext: ModelContext { get set }
```

## See Also

### Global objects

- [`calendar`](calendar.md) — The current calendar that views should use when handling dates.
- [`documentConfiguration`](documentconfiguration.md) — The configuration of a document in a [`DocumentGroup`](../documentgroup.md).
- [`locale`](locale.md) — The current locale that views should use.
- [`managedObjectContext`](managedobjectcontext.md)
- [`timeZone`](timezone.md) — The current time zone that views should use when handling dates.
- [`undoManager`](undomanager.md) — The undo manager used to register a view’s undo operations.
