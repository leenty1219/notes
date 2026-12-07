---
title: "EntityQueryComparatorMode"
path: /documentation/appintents/entityquerycomparatormode
url: https://developer.apple.com/documentation/appintents/entityquerycomparatormode
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# EntityQueryComparatorMode

*Enumeration*

Modes that determine how to apply a query’s comparators.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@frozen enum EntityQueryComparatorMode
```

## Topics

### Comparator modes

- [`EntityQueryComparatorMode.and`](entityquerycomparatormode/and.md)
- [`EntityQueryComparatorMode.or`](entityquerycomparatormode/or.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Searching for entities

- [`entities(matching:mode:sortedBy:limit:)`](entitypropertyquery/entities(matching_mode_sortedby_limit_)~eaeb5e.md) — Retrieves instances matching the supplied comparators.
- [`EntityPropertyQuery.Sort`](entitypropertyquery/sort.md)
- [`EntityPropertyQuery.ComparatorMode`](entitypropertyquery/comparatormode.md)
