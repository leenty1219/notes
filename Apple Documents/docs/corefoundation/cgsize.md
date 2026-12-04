---
title: "CGSize"
path: /documentation/corefoundation/cgsize
url: https://developer.apple.com/documentation/corefoundation/cgsize
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGSize

*Structure*

A structure that contains width and height values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGSize
```

## Overview

A [`CGSize`](cgsize.md) structure is sometimes used to represent a distance vector, rather than a physical size. As a vector, its values can be negative. To normalize a [`CGRect`](cgrect.md) structure so that its size is represented by positive values, call the [`standardized`](cgrect/standardized.md) function.

## Topics

### Geometric Properties

- [`width`](cgsize/width.md) — A width value.
- [`height`](cgsize/height.md) — A height value.

### Special Values

- [`zero`](cgsize/zero.md)
- [`init()`](cgsize/init().md) — Creates a size with zero width and height.

### Transforming Sizes

- [`applying(_:)`](cgsize/applying(__)~4859fa.md)

### Alternate Representations

- [`dictionaryRepresentation`](cgsize/dictionaryrepresentation.md)
- [`init(dictionaryRepresentation:)`](cgsize/init(dictionaryrepresentation_)~2c7776.md)
- [`customPlaygroundQuickLook`](cgsize/customplaygroundquicklook.md) — A custom playground Quick Look for this instance. *(deprecated)*

### Comparing Sizes

- [`CGSizeEqualToSize(_:_:)`](../coregraphics/cgsizeequaltosize(____)~c24c70.md) — Returns whether two sizes are equal.

### Initializers

- [`init(_:)`](cgsize/init(__)~00a2b9.md) — Convert `CVImageSize` to [`CGSize`](cgsize.md)
- [`init(width:height:)`](cgsize/init(width_height_)-2du3k~3c7f58.md)
- [`init(width:height:)`](cgsize/init(width_height_)-63ffm~772b9f.md)
- [`init(width:height:)`](cgsize/init(width_height_)-83b96~e087a2.md)

### Instance Properties

- [`formattedDescription`](cgsize/formatteddescription.md)

### Instance Methods

- [`equalTo(_:)`](cgsize/equalto(__)~53c539.md)

## Relationships

### Conforms To

- [`Animatable`](../swiftui/animatable.md) — A type that describes how to animate a property of a view.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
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
- [`CGVector`](cgvector.md) — A structure that contains a two-dimensional vector.
