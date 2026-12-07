---
title: "init(exactly:)"
path: /documentation/foundation/operationqueue/schedulertimetype/stride/init(exactly:)
url: https://developer.apple.com/documentation/foundation/operationqueue/schedulertimetype/stride/init(exactly:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(exactly:)

*Initializer*

Creates a stride using the specified integer, if it can be represented exactly.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init?<T>(exactly source: T) where T : BinaryInteger
```

## See Also

### Creating Scheduler Time Strides

- [`init(_:)`](init(__)~00a2b9.md) — Creates a stride using the specified time interval.
- [`init(floatLiteral:)`](init(floatliteral_)~a3d5c2.md) — Creates a stride using the specified floating-point value.
- [`init(integerLiteral:)`](init(integerliteral_)~bb979d.md) — Creates a stride using the specified integer value.
