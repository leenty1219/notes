---
title: "delegateSources"
path: /documentation/eventkit/ekeventstore/delegatesources
url: https://developer.apple.com/documentation/eventkit/ekeventstore/delegatesources
kind: property
module: EventKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 5.0+"
---

# delegateSources

*Instance Property*

The event sources delegated to the person using your app.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 5.0+

```swift
var delegateSources: [EKSource] { get }
```

## Discussion

By default, delegate event sources aren’t included in an event store’s [`sources`](sources.md). To access events and reminders in a delegate source:

1. Use [`init()`](init().md) to initialize an [`EKEventStore`](../ekeventstore.md).
2. Use [`requestAccess(to:completion:)`](requestaccess(to_completion_)~2c84c7.md) to request access to the desired entity types.
3. Get the delegate sources from the event store using [`delegateSources`](delegatesources.md).
4. After the request is granted, initialize another [`EKEventStore`](../ekeventstore.md) using [`init(sources:)`](init(sources_)~07fdf9.md), passing the delegate stores.

## See Also

### Accessing account sources

- [`sources`](sources.md) — An unordered array of objects that represent accounts that contain calendars.
- [`source(withIdentifier:)`](source(withidentifier_)~5f074e.md) — Locates an event source with the specified identifier.
