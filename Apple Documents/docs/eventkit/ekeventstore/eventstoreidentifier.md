---
title: "eventStoreIdentifier"
path: /documentation/eventkit/ekeventstore/eventstoreidentifier
url: https://developer.apple.com/documentation/eventkit/ekeventstore/eventstoreidentifier
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# eventStoreIdentifier

*Instance Property*

The unique identifier for the event store.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var eventStoreIdentifier: String { get }
```

## Discussion

If the store is damaged, it’s recreated and given a new identifier. If this value is different from a fetched value, you should take the appropriate action.

## See Also

### Creating event stores

- [`init()`](init().md) — Creates a new event store.
- [`init(sources:)`](init(sources_)~07fdf9.md) — Creates an event store that contains data for the specified sources.
