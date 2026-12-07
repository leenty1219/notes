---
title: "RunLoop.SchedulerTimeType.Stride"
path: /documentation/foundation/runloop/schedulertimetype/stride
url: https://developer.apple.com/documentation/foundation/runloop/schedulertimetype/stride
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RunLoop.SchedulerTimeType.Stride

*Structure*

The interval by which run loop times advance.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Stride
```

## Topics

### Creating Scheduler Time Strides

- [`init(_:)`](stride/init(__)~00a2b9.md) — Creates a run loop scheduler time interval from the given time interval.
- [`init(exactly:)`](stride/init(exactly_)~ca1432.md) — Creates a run loop scheduler time interval from a binary integer type.
- [`init(floatLiteral:)`](stride/init(floatliteral_)~a3d5c2.md) — Creates a run loop scheduler time interval from a floating-point seconds value.
- [`init(integerLiteral:)`](stride/init(integerliteral_)~bb979d.md) — Creates a run loop scheduler time interval from an integer seconds value.

### Converting to Seconds

- [`microseconds(_:)`](stride/microseconds(__)~59fae7.md) — Converts the specified number of microseconds into an instance of this scheduler time type.
- [`milliseconds(_:)`](stride/milliseconds(__)~16f23a.md) — Converts the specified number of milliseconds into an instance of this scheduler time type.
- [`nanoseconds(_:)`](stride/nanoseconds(__)~8390c0.md) — Converts the specified number of nanoseconds into an instance of this scheduler time type.
- [`seconds(_:)`](stride/seconds(__)-4kk8j~4914ac.md) — Converts the specified number of seconds, as a floating-point value, into an instance of this scheduler time type.
- [`seconds(_:)`](stride/seconds(__)-48wwk~bf569f.md) — Converts the specified number of seconds into an instance of this scheduler time type.

### Inspecting Stride Properties

- [`magnitude`](stride/magnitude.md) — The value of this time interval in seconds.
- [`timeInterval`](stride/timeinterval.md) — The value of this time interval in seconds.

### Operators

- [`*(_:_:)`](stride/_(____)~1f2dbd.md) — Returns the result of multiplying the values of the two arguments.
- [`*=(_:_:)`](stride/_=(____)~ab8f7c.md) — Multiplies the values of the two arguments, and assigns the result to the first argument.
- [`+(_:_:)`](stride/+(____)~18b903.md) — Returns the result of adding the values of the two arguments.
- [`+=(_:_:)`](stride/+=(____)~89f1d4.md) — Adds the values of the two arguments, and assigns the result to the first argument.
- [`-(_:_:)`](stride/-(____)~1104cb.md) — Returns the result of subtracting the second stride from the first.
- [`-=(_:_:)`](stride/-=(____)~cf2fc6.md) — Subtracts the second stride from the first and assigns the result to the first.
- [`<(_:_:)`](stride/_(____)~bdf795.md) — Returns a Boolean value indicating whether the first stride is less than the second.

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

### Working with Scheduler Time Intervals

- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Returns a run loop scheduler time calculated by advancing this instance’s time by the given interval.
- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance to another run loop scheduler time.
