---
title: "CFSwappedFloat32"
path: /documentation/corefoundation/cfswappedfloat32
url: https://developer.apple.com/documentation/corefoundation/cfswappedfloat32
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSwappedFloat32

*Structure*

Structure holding a 32-bit float value in a platform-independentbyte order.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSwappedFloat32
```

## Topics

### Initializers

- [`init()`](cfswappedfloat32/init().md)
- [`init(v:)`](cfswappedfloat32/init(v_)~506008.md)

### Instance Properties

- [`v`](cfswappedfloat32/v.md) — A 32-bit float value stored with a platform-independentbyte order.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CFSwappedFloat64`](cfswappedfloat64.md) — Structure holding a 64-bit float value in a platform-independentbyte order.
