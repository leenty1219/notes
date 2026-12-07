---
title: "CGVector"
path: /documentation/corefoundation/cgvector
url: https://developer.apple.com/documentation/corefoundation/cgvector
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGVector

*Structure*

A structure that contains a two-dimensional vector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGVector
```

## Topics

### Special Values

- [`zero`](cgvector/zero.md)
- [`init()`](cgvector/init().md) — Creates a vector whose components are both zero.

### Geometric Properties

- [`dx`](cgvector/dx.md) — The x component of the vector.
- [`dy`](cgvector/dy.md) — The y component of the vector.

### Initializers

- [`init(dx:dy:)`](cgvector/init(dx_dy_)-1cr8k~821bb4.md)
- [`init(dx:dy:)`](cgvector/init(dx_dy_)-57w7m~88e35d.md)
- [`init(dx:dy:)`](cgvector/init(dx_dy_)-5dw92~4760f7.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`CGAffineTransform`](cgaffinetransform.md)
- [`CGAffineTransformComponents`](cgaffinetransformcomponents.md)
- [`CGFloat`](cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`CGPoint`](cgpoint.md)
- [`CGRect`](cgrect.md)
- [`CGSize`](cgsize.md) — A structure that contains width and height values.
