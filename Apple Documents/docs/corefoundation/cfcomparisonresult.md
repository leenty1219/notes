---
title: "CFComparisonResult"
path: /documentation/corefoundation/cfcomparisonresult
url: https://developer.apple.com/documentation/corefoundation/cfcomparisonresult
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFComparisonResult

*Enumeration*

Constants returned by comparison functions, indicating whether a value is equal to, less than, or greater than another value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFComparisonResult
```

## Topics

### Constants

- [`CFComparisonResult.compareLessThan`](cfcomparisonresult/comparelessthan.md) — Returned by a comparison function if the first value is less than the second value.
- [`CFComparisonResult.compareEqualTo`](cfcomparisonresult/compareequalto.md) — Returned by a comparison function if the first value is equal to the second value.
- [`CFComparisonResult.compareGreaterThan`](cfcomparisonresult/comparegreaterthan.md) — Returned by a comparison function if the first value is greater than the second value.

### Initializers

- [`init(rawValue:)`](cfcomparisonresult/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Value Not Found](value-not-found.md) — Special value returned when a Core Foundation function cannot locate a requested value.
- [Current Framework Version Number](current-framework-version-number.md) — Current version number of the Core Foundation framework.
- [Framework Version Numbers](framework-version-numbers.md) — Version numbers of the Core Foundation framework.
