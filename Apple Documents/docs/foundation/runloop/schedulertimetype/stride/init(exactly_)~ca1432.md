---
title: "init(exactly:)"
path: /documentation/foundation/runloop/schedulertimetype/stride/init(exactly:)
url: https://developer.apple.com/documentation/foundation/runloop/schedulertimetype/stride/init(exactly:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(exactly:)

*Initializer*

Creates a run loop scheduler time interval from a binary integer type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init?<T>(exactly source: T) where T : BinaryInteger
```

## Discussion

If `exactly` can’t convert to an `Int`, the resulting time interval is `nil`.

## See Also

### Creating Scheduler Time Strides

- [`init(_:)`](init(__)~00a2b9.md) — Creates a run loop scheduler time interval from the given time interval.
- [`init(floatLiteral:)`](init(floatliteral_)~a3d5c2.md) — Creates a run loop scheduler time interval from a floating-point seconds value.
- [`init(integerLiteral:)`](init(integerliteral_)~bb979d.md) — Creates a run loop scheduler time interval from an integer seconds value.
