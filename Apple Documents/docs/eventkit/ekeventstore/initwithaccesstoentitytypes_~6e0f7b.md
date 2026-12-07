---
title: "initWithAccessToEntityTypes:"
path: /documentation/eventkit/ekeventstore/initwithaccesstoentitytypes:
url: https://developer.apple.com/documentation/eventkit/ekeventstore/initwithaccesstoentitytypes:
kind: method
module: EventKit
platforms: "macOS 10.8+ (deprecated 10.9)"
---

# initWithAccessToEntityTypes:

*Instance Method*

Initializes access to the event store with support for the given entity type.

**Availability:** macOS 10.8+ (deprecated 10.9)

```occ
- (id) initWithAccessToEntityTypes:(EKEntityMask) entityTypes;
```

## Parameters

- `entityTypes`: The event or reminder entity mask.

## Return Value

The event store.

## See Also

### Creating event stores

- [`init()`](init().md) — Creates a new event store.
- [`init(sources:)`](init(sources_)~07fdf9.md) — Creates an event store that contains data for the specified sources.
- [`eventStoreIdentifier`](eventstoreidentifier.md) — The unique identifier for the event store.
