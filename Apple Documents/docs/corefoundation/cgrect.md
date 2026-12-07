---
title: "CGRect"
path: /documentation/corefoundation/cgrect
url: https://developer.apple.com/documentation/corefoundation/cgrect
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGRect

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGRect
```

## Topics

### Initializers

- [`init()`](cgrect/init().md)
- [`init(dictionaryRepresentation:)`](cgrect/init(dictionaryrepresentation_)~2c7776.md)
- [`init(origin:size:)`](cgrect/init(origin_size_)~c45e62.md)
- [`init(x:y:width:height:)`](cgrect/init(x_y_width_height_)-27bxn~3d86cb.md)
- [`init(x:y:width:height:)`](cgrect/init(x_y_width_height_)-3kjh6~0b5a44.md)
- [`init(x:y:width:height:)`](cgrect/init(x_y_width_height_)-3xq19~a7b4c5.md)

### Instance Properties

- [`customPlaygroundQuickLook`](cgrect/customplaygroundquicklook.md) — A custom playground Quick Look for this instance. *(deprecated)*
- [`dictionaryRepresentation`](cgrect/dictionaryrepresentation.md)
- [`formattedDescription`](cgrect/formatteddescription.md)
- [`height`](cgrect/height.md)
- [`integral`](cgrect/integral.md)
- [`isEmpty`](cgrect/isempty.md)
- [`isInfinite`](cgrect/isinfinite.md)
- [`isNull`](cgrect/isnull.md)
- [`maxX`](cgrect/maxx.md)
- [`maxY`](cgrect/maxy.md)
- [`midX`](cgrect/midx.md)
- [`midY`](cgrect/midy.md)
- [`minX`](cgrect/minx.md)
- [`minY`](cgrect/miny.md)
- [`origin`](cgrect/origin.md)
- [`size`](cgrect/size.md)
- [`standardized`](cgrect/standardized.md)
- [`width`](cgrect/width.md)

### Instance Methods

- [`applying(_:)`](cgrect/applying(__)~4859fa.md)
- [`clip()`](cgrect/clip().md) — Modifies the current graphics context clipping path by intersecting it with this rect. This permanently modifies the graphics state, so the current state should be saved beforehand and restored afterwards.
- [`contains(_:)`](cgrect/contains(__)-6n2uh~095bdb.md)
- [`contains(_:)`](cgrect/contains(__)-8fdse~5d06d1.md)
- [`divided(atDistance:from:)`](cgrect/divided(atdistance_from_)~46caf7.md)
- [`equalTo(_:)`](cgrect/equalto(__)~53c539.md)
- [`fill(using:)`](cgrect/fill(using_)~b6dbfa.md) — Fills this rect in the current NSGraphicsContext in the context’s fill color. The compositing operation of the fill defaults to the context’s compositing operation, not necessarily using `.copy` like `NSRectFill()`.
- [`frame(withWidth:using:)`](cgrect/frame(withwidth_using_)~e25a40.md) — Draws a frame around the inside of this rect in the current NSGraphicsContext in the context’s fill color The compositing operation of the fill defaults to the context’s compositing operation, not necessarily using `.copy` like `NSFrameR...
- [`inset(by:)`](cgrect/inset(by_)~cff5c2.md)
- [`insetBy(dx:dy:)`](cgrect/insetby(dx_dy_)~5084ca.md)
- [`intersection(_:)`](cgrect/intersection(__)~702b8e.md)
- [`intersects(_:)`](cgrect/intersects(__)~05159f.md)
- [`offsetBy(dx:dy:)`](cgrect/offsetby(dx_dy_)~360d0e.md)
- [`union(_:)`](cgrect/union(__)~601923.md)

### Type Properties

- [`infinite`](cgrect/infinite.md)
- [`null`](cgrect/null.md)
- [`zero`](cgrect/zero.md)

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
- [`CGSize`](cgsize.md) — A structure that contains width and height values.
- [`CGVector`](cgvector.md) — A structure that contains a two-dimensional vector.
