---
title: "ImmediateScheduler.SchedulerTimeType.Stride"
path: /documentation/combine/immediatescheduler/schedulertimetype/stride
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype/stride
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ImmediateScheduler.SchedulerTimeType.Stride

*Structure*

The increment by which the immediate scheduler counts time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Stride
```

## Topics

### Creating Scheduler Time Strides

- [`init(_:)`](stride/init(__)~00a2b9.md) — Creates an immediate scheduler time interval from the given time interval.
- [`init(exactly:)`](stride/init(exactly_)~ca1432.md) — Creates an immediate scheduler time interval from a binary integer type.
- [`init(floatLiteral:)`](stride/init(floatliteral_)~a3d5c2.md) — Creates an immediate scheduler time interval from a floating-point seconds value.
- [`init(integerLiteral:)`](stride/init(integerliteral_)~bb979d.md) — Creates an immediate scheduler time interval from an integer seconds value.

### Creating Scheduler Time Strides from Seconds

- [`microseconds(_:)`](stride/microseconds(__)~59fae7.md) — Converts the specified number of microseconds into an instance of this scheduler time type.
- [`milliseconds(_:)`](stride/milliseconds(__)~16f23a.md) — Converts the specified number of milliseconds into an instance of this scheduler time type.
- [`nanoseconds(_:)`](stride/nanoseconds(__)~8390c0.md) — Converts the specified number of nanoseconds into an instance of this scheduler time type.
- [`seconds(_:)`](stride/seconds(__)-8lm65~4a0b61.md) — Converts the specified number of seconds, as a floating-point value, into an instance of this scheduler time type.
- [`seconds(_:)`](stride/seconds(__)-9uwki~dd51c4.md) — Converts the specified number of seconds into an instance of this scheduler time type.

### Declaring Timekeeping Types

- [`ImmediateScheduler.SchedulerTimeType.Stride.FloatLiteralType`](stride/floatliteraltype.md) — The type used when evaluating floating-point literals.
- [`ImmediateScheduler.SchedulerTimeType.Stride.IntegerLiteralType`](stride/integerliteraltype.md) — The type used when evaluating integer literals.
- [`ImmediateScheduler.SchedulerTimeType.Stride.Magnitude`](stride/magnitude-swift.typealias.md) — The type used for expressing the stride’s magnitude.

### Expressing Scheduler Time Strides as Seconds

- [`magnitude`](stride/magnitude-swift.property.md) — The value of this time interval in seconds.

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
- [`SchedulerTimeIntervalConvertible`](../../schedulertimeintervalconvertible.md) — A protocol that provides a scheduler with an expression for relative time.
- [`SignedNumeric`](../../../swift/signednumeric.md) — A numeric type with a negation operation.
