---
title: "type"
path: /documentation/coredata/nspersistentcloudkitcontainer/event/type
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainer/event/type
kind: property
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# type

*Instance Property*

The type of event, either setup, import, or export.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var type: NSPersistentCloudKitContainer.EventType { get }
```

## See Also

### Inspecting Event Properties

- [`identifier`](identifier.md) — A unique identifier for the event in a container.
- [`storeIdentifier`](storeidentifier.md) — The associated store identifier in the container for the event.
- [`succeeded`](succeeded.md) — A Boolean value that indicates whether the operation the event represents is successful.
- [`startDate`](startdate.md) — The start date of the operation that the event represents.
- [`endDate`](enddate.md) — The end date of the operation that the event represents.
- [`error`](error.md) — An error that indicates why an operation fails.
