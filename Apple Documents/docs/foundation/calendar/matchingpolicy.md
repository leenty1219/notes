---
title: "Calendar.MatchingPolicy"
path: /documentation/foundation/calendar/matchingpolicy
url: https://developer.apple.com/documentation/foundation/calendar/matchingpolicy
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar.MatchingPolicy

*Enumeration*

A hint to the search algorithm to control the method used for searching for dates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum MatchingPolicy
```

## Topics

### Enumeration Cases

- [`Calendar.MatchingPolicy.nextTime`](matchingpolicy/nexttime.md) — If there is no matching time before the end of the next instance of the next higher component to the highest specified component in the `DateComponents` argument, the algorithm will return the next existing time which exists.
- [`Calendar.MatchingPolicy.nextTimePreservingSmallerComponents`](matchingpolicy/nexttimepreservingsmallercomponents.md) — If specified, and there is no matching time before the end of the next instance of the next higher component to the highest specified component in the `DateComponents` argument, the method returns the next existing value of the missing c...
- [`Calendar.MatchingPolicy.previousTimePreservingSmallerComponents`](matchingpolicy/previoustimepreservingsmallercomponents.md) — If there is no matching time before the end of the next instance of the next higher component to the highest specified component in the `DateComponents` argument, the algorithm will return the previous existing value of the missing compo...
- [`Calendar.MatchingPolicy.strict`](matchingpolicy/strict.md) — If specified, the algorithm travels as far forward or backward as necessary looking for a match.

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
- [`Calendar.RepeatedTimePolicy`](repeatedtimepolicy.md) — Determines which result to use when a time is repeated on a day in a calendar (for example, during a daylight saving transition when the times between 2:00am and 3:00am may happen twice).
