---
title: "Calendar.RepeatedTimePolicy"
path: /documentation/foundation/calendar/repeatedtimepolicy
url: https://developer.apple.com/documentation/foundation/calendar/repeatedtimepolicy
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar.RepeatedTimePolicy

*Enumeration*

Determines which result to use when a time is repeated on a day in a calendar (for example, during a daylight saving transition when the times between 2:00am and 3:00am may happen twice).

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum RepeatedTimePolicy
```

## Topics

### Enumeration Cases

- [`Calendar.RepeatedTimePolicy.first`](repeatedtimepolicy/first.md) — If there are two or more matching times (all the components are the same, including isLeapMonth) before the end of the next instance of the next higher component to the highest specified component, then the algorithm will return the firs...
- [`Calendar.RepeatedTimePolicy.last`](repeatedtimepolicy/last.md) — If there are two or more matching times (all the components are the same, including isLeapMonth) before the end of the next instance of the next higher component to the highest specified component, then the algorithm will return the last...

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scanning Dates

- [`startOfDay(for:)`](startofday(for_)~086336.md) — Returns the first moment of a given Date, as a Date.
- [`enumerateDates(startingAfter:matching:matchingPolicy:repeatedTimePolicy:direction:using:)`](enumeratedates(startingafter_matching_matchingpolicy_repeatedtimepolicy_direction_using_)~0f238b.md) — Computes the dates which match (or most closely match) a given set of components, and calls the closure once for each of them, until the enumeration is stopped.
- [`nextDate(after:matching:matchingPolicy:repeatedTimePolicy:direction:)`](nextdate(after_matching_matchingpolicy_repeatedtimepolicy_direction_)~26a4f8.md) — Computes the next date which matches (or most closely matches) a given set of components.
- [`Calendar.MatchingPolicy`](matchingpolicy.md) — A hint to the search algorithm to control the method used for searching for dates.
