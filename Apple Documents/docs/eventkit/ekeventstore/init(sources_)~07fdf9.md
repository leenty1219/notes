---
title: "init(sources:)"
path: /documentation/eventkit/ekeventstore/init(sources:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/init(sources:)
kind: init
module: EventKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, visionOS 1.0+, watchOS 9.0+"
---

# init(sources:)

*Initializer*

Creates an event store that contains data for the specified sources.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.11+, visionOS 1.0+, watchOS 9.0+

```swift
init(sources: [EKSource])
```

## Parameters

- `sources`: An array of sources the event store should contain. This array may include delegate sources.

## Return Value

An event store that contains data for a specific collection of event sources.

## See Also

### Creating event stores

- [`init()`](init().md) — Creates a new event store.
- [`eventStoreIdentifier`](eventstoreidentifier.md) — The unique identifier for the event store.
