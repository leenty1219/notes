---
title: "NSSpecifierTest.TestComparisonOperation"
path: /documentation/foundation/nsspecifiertest/testcomparisonoperation
url: https://developer.apple.com/documentation/foundation/nsspecifiertest/testcomparisonoperation
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSpecifierTest.TestComparisonOperation

*Enumeration*

These are passed to  [`init(objectSpecifier:comparisonOperator:test:)`](init(objectspecifier_comparisonoperator_test_)~a73205.md) to specify the comparison operator.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum TestComparisonOperation
```

## Topics

### Constants

- [`NSSpecifierTest.TestComparisonOperation.equal`](testcomparisonoperation/equal.md) — Binary comparison operator that results in true if the two objects are equal.
- [`NSSpecifierTest.TestComparisonOperation.lessThanOrEqual`](testcomparisonoperation/lessthanorequal.md) — Binary comparison operator that results in true if the value of the test object is equal to or less than the value of the other object.
- [`NSSpecifierTest.TestComparisonOperation.lessThan`](testcomparisonoperation/lessthan.md) — Binary comparison operator that results in true if the value of the test object is less than the value of the other object.
- [`NSSpecifierTest.TestComparisonOperation.greaterThanOrEqual`](testcomparisonoperation/greaterthanorequal.md) — Binary comparison operator that results in true if the value of the test object is greater than or equal to the value of the other object.
- [`NSSpecifierTest.TestComparisonOperation.greaterThan`](testcomparisonoperation/greaterthan.md) — Binary comparison operator that results in true if the value of the test object is greater than the value of the other object.
- [`NSSpecifierTest.TestComparisonOperation.beginsWith`](testcomparisonoperation/beginswith.md) — Binary containment operator that results in true if the test object is a list or string that matches the beginning of the other object (which is also a list or string).
- [`NSSpecifierTest.TestComparisonOperation.endsWith`](testcomparisonoperation/endswith.md) — Binary containment operator that results in true if the test object is a list or string that matches the end of the other object (which is also a list or string).
- [`NSSpecifierTest.TestComparisonOperation.contains`](testcomparisonoperation/contains.md) — Binary containment operator that results in true if the test object is a list or string that matches the other object (which is also a list or string) at any location.

### Initializers

- [`init(rawValue:)`](testcomparisonoperation/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
