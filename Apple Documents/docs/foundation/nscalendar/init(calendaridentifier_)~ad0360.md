---
title: "init(calendarIdentifier:)"
path: /documentation/foundation/nscalendar/init(calendaridentifier:)
url: https://developer.apple.com/documentation/foundation/nscalendar/init(calendaridentifier:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(calendarIdentifier:)

*Initializer*

Initializes a calendar according to a given identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(calendarIdentifier ident: NSCalendar.Identifier)
```

## Parameters

- `ident`: The identifier for the new calendar. For valid identifiers, see `Calendar Identifiers`.

## Return Value

The initialized calendar, or `nil` if the identifier is unknown (if, for example, it is either an unrecognized string or the calendar is not supported by the current version of the operating system).

## See Also

### Related Documentation

- [`calendarIdentifier`](calendaridentifier.md) — An identifier for the calendar.
- [`autoupdatingCurrent`](autoupdatingcurrent.md) — A calendar that tracks changes to user’s preferred calendar.

### Creating and Initializing Calendars

- [`init(identifier:)`](init(identifier_)~f2299b.md) — Creates a new calendar specified by a given identifier.
- [`NSCalendar.Identifier`](identifier.md) — The supported calendar types.
