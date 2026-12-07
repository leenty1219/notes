---
title: "calendars(for:)"
path: /documentation/eventkit/eksource/calendars(for:)
url: https://developer.apple.com/documentation/eventkit/eksource/calendars(for:)
kind: method
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# calendars(for:)

*Instance Method*

Returns the calendars that belong to this source object that support a particular entity type.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
func calendars(for entityType: EKEntityType) -> Set<EKCalendar>
```

## Parameters

- `entityType`: The entity type of either an event or a reminder.

## Return Value

The calendars belonging to this source that support the entity type.

## See Also

### Related Documentation

- [`EKEntityMask`](../ekentitymask.md) — A bitmask of `EKEntityType` for specifying multiple entities at once.

### Accessing Calendars

- [`calendars`](calendars.md) — The calendars that belong to this source object. *(deprecated)*
