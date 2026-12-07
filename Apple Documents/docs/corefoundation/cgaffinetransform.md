---
title: "CGAffineTransform"
path: /documentation/corefoundation/cgaffinetransform
url: https://developer.apple.com/documentation/corefoundation/cgaffinetransform
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGAffineTransform

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGAffineTransform
```

## Topics

### Initializers

- [`init()`](cgaffinetransform/init().md)
- [`init(_:)`](cgaffinetransform/init(__)~00a2b9.md)
- [`init(_:_:_:_:_:_:)`](cgaffinetransform/init(____________)~e9fa50.md)
- [`init(a:b:c:d:tx:ty:)`](cgaffinetransform/init(a_b_c_d_tx_ty_)~00f184.md)
- [`init(rotationAngle:)`](cgaffinetransform/init(rotationangle_)~73d5f2.md)
- [`init(scaleX:y:)`](cgaffinetransform/init(scalex_y_)~291361.md)
- [`init(translationX:y:)`](cgaffinetransform/init(translationx_y_)~bdbccb.md)

### Instance Properties

- [`a`](cgaffinetransform/a.md)
- [`b`](cgaffinetransform/b.md)
- [`c`](cgaffinetransform/c.md)
- [`d`](cgaffinetransform/d.md)
- [`isIdentity`](cgaffinetransform/isidentity.md)
- [`tx`](cgaffinetransform/tx.md)
- [`ty`](cgaffinetransform/ty.md)

### Instance Methods

- [`concatenating(_:)`](cgaffinetransform/concatenating(__)~7c10ee.md)
- [`decomposed()`](cgaffinetransform/decomposed().md)
- [`inverted()`](cgaffinetransform/inverted().md)
- [`rotated(by:)`](cgaffinetransform/rotated(by_)~78d1cf.md)
- [`scaledBy(x:y:)`](cgaffinetransform/scaledby(x_y_)~3bf16e.md)
- [`translatedBy(x:y:)`](cgaffinetransform/translatedby(x_y_)~06126c.md)

### Type Properties

- [`identity`](cgaffinetransform/identity.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Structures

- [`CGAffineTransformComponents`](cgaffinetransformcomponents.md)
- [`CGFloat`](cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`CGPoint`](cgpoint.md)
- [`CGRect`](cgrect.md)
- [`CGSize`](cgsize.md) — A structure that contains width and height values.
- [`CGVector`](cgvector.md) — A structure that contains a two-dimensional vector.
