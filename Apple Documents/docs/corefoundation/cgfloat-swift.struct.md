---
title: "CGFloat"
path: /documentation/corefoundation/cgfloat-swift.struct
url: https://developer.apple.com/documentation/corefoundation/cgfloat-swift.struct
kind: struct
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS, watchOS 1.0+"
---

# CGFloat

*Structure*

The basic type for floating-point scalar values in Core Graphics and related frameworks.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS, watchOS 1.0+

```swift
@frozen struct CGFloat
```

## Overview

The size and precision of this type depend on the CPU architecture. When you build for a 64-bit CPU, the [CGFloat](https://developer.apple.com/library/archive/releasenotes/Foundation/RN-FoundationOlderNotes/index.html#//apple_ref/doc/uid/TP40008080-TRANSLATED_CHAPTER_965-TRANSLATED_DEST_121) type is a 64-bit, IEEE double-precision floating point type, equivalent to the [`Double`](../swift/double.md) type. When you build for a 32-bit CPU, the [CGFloat](https://developer.apple.com/library/archive/releasenotes/Foundation/RN-FoundationOlderNotes/index.html#//apple_ref/doc/uid/TP40008080-TRANSLATED_CHAPTER_965-TRANSLATED_DEST_121) type is a 32-bit, IEEE single-precision floating point type, equivalent to the [`Float`](../swift/float.md) type.

## Topics

### Initializers

- [`init()`](cgfloat-swift.struct/init().md) — Create an instance initialized to zero.
- [`init(_:)`](cgfloat-swift.struct/init(__)-7dkuk~afe29e.md) — Create an instance initialized to `value`.
- [`init(_:)`](cgfloat-swift.struct/init(__)-99gmf~21125f.md) — Creates a new value, rounded to the closest possible representation.
- [`init(bitPattern:)`](cgfloat-swift.struct/init(bitpattern_)~5d0d79.md)
- [`init(exactly:)`](cgfloat-swift.struct/init(exactly_)~ca1432.md)
- [`init(nan:signaling:)`](cgfloat-swift.struct/init(nan_signaling_)~634b3a.md)
- [`init(truncating:)`](cgfloat-swift.struct/init(truncating_)~01c089.md)

### Instance Properties

- [`bitPattern`](cgfloat-swift.struct/bitpattern.md)
- [`native`](cgfloat-swift.struct/native.md) — The native value.

### Type Aliases

- [`CGFloat.NativeType`](cgfloat-swift.struct/nativetype.md) — The native type used to store the `CGFloat`.

### Default Implementations

- [CustomReflectable Implementations](cgfloat-swift.struct/customreflectable-implementations.md)
- [CustomStringConvertible Implementations](cgfloat-swift.struct/customstringconvertible-implementations.md)
- [ExpressibleByFloatLiteral Implementations](cgfloat-swift.struct/expressiblebyfloatliteral-implementations.md)
- [ExpressibleByIntegerLiteral Implementations](cgfloat-swift.struct/expressiblebyintegerliteral-implementations.md)
- [Hashable Implementations](cgfloat-swift.struct/hashable-implementations.md)
- [Strideable Implementations](cgfloat-swift.struct/strideable-implementations.md)

## Relationships

### Conforms To

- [`AdditiveArithmetic`](../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`Animatable`](../swiftui/animatable.md) — A type that describes how to animate a property of a view.
- [`BinaryFloatingPoint`](../swift/binaryfloatingpoint.md) — A radix-2 (binary) floating-point type.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`FloatingPoint`](../swift/floatingpoint.md) — A floating-point numeric type.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Numeric`](../swift/numeric.md) — A type with values that support multiplication.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SignedNumeric`](../swift/signednumeric.md) — A numeric type with a negation operation.
- [`Strideable`](../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.
- [`VectorArithmetic`](../swiftui/vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.

## See Also

### Structures

- [`CGAffineTransform`](cgaffinetransform.md)
- [`CGAffineTransformComponents`](cgaffinetransformcomponents.md)
- [`CGPoint`](cgpoint.md)
- [`CGRect`](cgrect.md)
- [`CGSize`](cgsize.md) — A structure that contains width and height values.
- [`CGVector`](cgvector.md) — A structure that contains a two-dimensional vector.
