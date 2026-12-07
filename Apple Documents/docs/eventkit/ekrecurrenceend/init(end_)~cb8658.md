---
title: "init(end:)"
path: /documentation/eventkit/ekrecurrenceend/init(end:)
url: https://developer.apple.com/documentation/eventkit/ekrecurrenceend/init(end:)
kind: init
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# init(end:)

*Initializer*

Initializes and returns a date-based recurrence end with a given end date.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(end endDate: Date)
```

## Parameters

- `endDate`: The end date.

## Return Value

The initialized recurrence end.

## Discussion

The end date argument must be a valid `NSDate` and not `nil`; otherwise an exception will be raised.

## See Also

### Related Documentation

- [Calendar and Reminders Programming Guide](https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/EventKitProgGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009765)

### Creating a Recurrence End

- [`init(occurrenceCount:)`](init(occurrencecount_)~9a0c9c.md) — Initializes and returns a count-based recurrence end with a given maximum occurrence count.
