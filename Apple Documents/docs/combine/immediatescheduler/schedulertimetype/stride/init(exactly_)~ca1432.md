---
title: "init(exactly:)"
path: /documentation/combine/immediatescheduler/schedulertimetype/stride/init(exactly:)
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype/stride/init(exactly:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(exactly:)

*Initializer*

Creates an immediate scheduler time interval from a binary integer type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init?<T>(exactly source: T) where T : BinaryInteger
```

## Discussion

If `exactly` can’t convert to an `Int`, the resulting time interval is `nil`.

## See Also

### Creating Scheduler Time Strides

- [`init(_:)`](init(__)~00a2b9.md) — Creates an immediate scheduler time interval from the given time interval.
- [`init(floatLiteral:)`](init(floatliteral_)~a3d5c2.md) — Creates an immediate scheduler time interval from a floating-point seconds value.
- [`init(integerLiteral:)`](init(integerliteral_)~bb979d.md) — Creates an immediate scheduler time interval from an integer seconds value.
