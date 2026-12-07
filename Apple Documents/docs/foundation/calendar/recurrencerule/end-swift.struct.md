---
title: "Calendar.RecurrenceRule.End"
path: /documentation/foundation/calendar/recurrencerule/end-swift.struct
url: https://developer.apple.com/documentation/foundation/calendar/recurrencerule/end-swift.struct
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Calendar.RecurrenceRule.End

*Structure*

When a recurring event stops recurring.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
struct End
```

## Topics

### Instance Properties

- [`date`](end-swift.struct/date.md) — The latest date when the event may occur This value is set when the struct was initialized with `.afterDate()`
- [`occurrences`](end-swift.struct/occurrences.md) — At most many times the event may occur This value is set when the struct was initialized with `.afterOccurrences()`

### Type Properties

- [`never`](end-swift.struct/never.md) — The event repeats indefinitely

### Type Methods

- [`afterDate(_:)`](end-swift.struct/afterdate(__)~0c2e95.md) — The event stops repeating after a given date
- [`afterOccurrences(_:)`](end-swift.struct/afteroccurrences(__)~beaf13.md) — The event stops repeating after a given number of times

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
