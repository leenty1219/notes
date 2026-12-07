---
title: "CFSwappedFloat64"
path: /documentation/corefoundation/cfswappedfloat64
url: https://developer.apple.com/documentation/corefoundation/cfswappedfloat64
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSwappedFloat64

*Structure*

Structure holding a 64-bit float value in a platform-independentbyte order.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSwappedFloat64
```

## Topics

### Initializers

- [`init()`](cfswappedfloat64/init().md)
- [`init(v:)`](cfswappedfloat64/init(v_)~506008.md)

### Instance Properties

- [`v`](cfswappedfloat64/v.md) — A 64-bit float value stored with a platform-independentbyte order.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFSwappedFloat32`](cfswappedfloat32.md) — Structure holding a 32-bit float value in a platform-independentbyte order.
