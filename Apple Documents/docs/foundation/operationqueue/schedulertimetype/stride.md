---
title: "OperationQueue.SchedulerTimeType.Stride"
path: /documentation/foundation/operationqueue/schedulertimetype/stride
url: https://developer.apple.com/documentation/foundation/operationqueue/schedulertimetype/stride
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# OperationQueue.SchedulerTimeType.Stride

*Structure*

The interval by which operation queue times advance.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Stride
```

## Topics

### Managing Stride Properties

- [`timeInterval`](stride/timeinterval.md) — The value of this time interval, in seconds.
- [`magnitude`](stride/magnitude.md) — The value of this time interval, in seconds.

### Creating Scheduler Time Strides

- [`init(_:)`](stride/init(__)~00a2b9.md) — Creates a stride using the specified time interval.
- [`init(exactly:)`](stride/init(exactly_)~ca1432.md) — Creates a stride using the specified integer, if it can be represented exactly.
- [`init(floatLiteral:)`](stride/init(floatliteral_)~a3d5c2.md) — Creates a stride using the specified floating-point value.
- [`init(integerLiteral:)`](stride/init(integerliteral_)~bb979d.md) — Creates a stride using the specified integer value.

## Relationships

### Conforms To

- [`AdditiveArithmetic`](../../../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`Comparable`](../../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByFloatLiteral`](../../../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../../../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Numeric`](../../../swift/numeric.md) — A type with values that support multiplication.
- [`SchedulerTimeIntervalConvertible`](../../../combine/schedulertimeintervalconvertible.md) — A protocol that provides a scheduler with an expression for relative time.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SignedNumeric`](../../../swift/signednumeric.md) — A numeric type with a negation operation.

## See Also

### Managing Scheduler Time Type Properties

- [`date`](date.md) — The date this type represents.
- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Calculates an operation queue scheduler time by advancing the scheduler time type’s date by the given interval.
- [`distance(to:)`](distance(to_)~55ea9d.md) — The distance to another operation queue scheduler time.
