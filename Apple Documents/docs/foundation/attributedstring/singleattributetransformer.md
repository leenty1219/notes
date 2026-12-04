---
title: "AttributedString.SingleAttributeTransformer"
path: /documentation/foundation/attributedstring/singleattributetransformer
url: https://developer.apple.com/documentation/foundation/attributedstring/singleattributetransformer
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.SingleAttributeTransformer

*Structure*

A type that transforms an attribute by altering its range or value, or by replacing it entirely.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency struct SingleAttributeTransformer<T> where T : AttributedStringKey, T.Value : Sendable
```

## Overview

For simple transformations, the closure you provide to the `transformingAttributes(…)` methods of [`AttributedString`](../attributedstring.md) can use this instance to change the attribute’s value. You can also use this instance to change the range of the string that the attribute applies to. To completely replace the attribute with an attribute of a different type, use [`replace(with:value:)`](singleattributetransformer/replace(with_value_)-6bn0e~ec54f6.md).

## Topics

### Accessing the Attribute’s Range

- [`range`](singleattributetransformer/range.md) — The range of the attribute in the attributed string.

### Accessing the Attribute’s Value

- [`value`](singleattributetransformer/value.md) — The value of the attribute.

### Replacing Attributes

- [`replace(with:value:)`](singleattributetransformer/replace(with_value_)-6bn0e~ec54f6.md) — Replaces an attribute with a different attribute.
- [`replace(with:value:)`](singleattributetransformer/replace(with_value_)-xg8b~2816db.md) — Replaces an attribute with a different attribute that a key path identifies.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Transforming Attributes

- [`transformingAttributes(_:_:)`](transformingattributes(____)-9prm2~3d605d.md) — Returns an attributed string by calling a closure that transforms one attribute of a source attributed string.
- [`transformingAttributes(_:_:)`](transformingattributes(____)-64qnl~13df67.md) — Returns an attributed string by calling a closure that transforms one attribute, which a key path identifies, of a source attributed string.
- [`transformingAttributes(_:_:_:)`](transformingattributes(______)-7kw1o~af51fd.md) — Returns an attributed string by calling a closure that transforms two attributes of a source attributed string.
- [`transformingAttributes(_:_:_:)`](transformingattributes(______)-8gt2n~bc99ce.md) — Returns an attributed string created by calling a closure that transforms two attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:)`](transformingattributes(________)-4owv7~e7e776.md) — Returns an attributed string by calling a closure that transforms three attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:)`](transformingattributes(________)-5xmlf~b3cd23.md) — Returns an attributed string by calling a closure that transforms three attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:)`](transformingattributes(__________)-9uodg~5982cb.md) — Returns an attributed string by calling a closure that transforms four attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:)`](transformingattributes(__________)-all0~7bb481.md) — Returns an attributed string created by calling a closure that transforms four attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:_:)`](transformingattributes(____________)-3i7ac~feae49.md) — Returns an attributed string created by calling a closure that transforms five attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:_:)`](transformingattributes(____________)-9hppo~b23fc1.md) — Returns an attributed string created by calling a closure that transforms five attributes, which key paths identify, of a source attributed string.
