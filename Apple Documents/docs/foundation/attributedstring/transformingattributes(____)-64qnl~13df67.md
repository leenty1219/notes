---
title: "transformingAttributes(_:_:)"
path: /documentation/foundation/attributedstring/transformingattributes(_:_:)-64qnl
url: https://developer.apple.com/documentation/foundation/attributedstring/transformingattributes(_:_:)-64qnl
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# transformingAttributes(_:_:)

*Instance Method*

Returns an attributed string by calling a closure that transforms one attribute, which a key path identifies, of a source attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency func transformingAttributes<K>(_ k: KeyPath<AttributeDynamicLookup, K>, _ c: (inout AttributedString.SingleAttributeTransformer<K>) -> Void) -> AttributedString where K : AttributedStringKey, K.Value : Sendable
```

## Parameters

- `k`: The key path to the [`AttributedStringKey`](../attributedstringkey.md) that identifies the attribute to transform.
- `c`: The closure that receives an [`AttributedString.SingleAttributeTransformer`](singleattributetransformer.md) that you use to access and alter the attribute’s range and value.

## Return Value

An attributed string with the applied transformation to the specified attribute.

## See Also

### Transforming Attributes

- [`transformingAttributes(_:_:)`](transformingattributes(____)-9prm2~3d605d.md) — Returns an attributed string by calling a closure that transforms one attribute of a source attributed string.
- [`transformingAttributes(_:_:_:)`](transformingattributes(______)-7kw1o~af51fd.md) — Returns an attributed string by calling a closure that transforms two attributes of a source attributed string.
- [`transformingAttributes(_:_:_:)`](transformingattributes(______)-8gt2n~bc99ce.md) — Returns an attributed string created by calling a closure that transforms two attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:)`](transformingattributes(________)-4owv7~e7e776.md) — Returns an attributed string by calling a closure that transforms three attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:)`](transformingattributes(________)-5xmlf~b3cd23.md) — Returns an attributed string by calling a closure that transforms three attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:)`](transformingattributes(__________)-9uodg~5982cb.md) — Returns an attributed string by calling a closure that transforms four attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:)`](transformingattributes(__________)-all0~7bb481.md) — Returns an attributed string created by calling a closure that transforms four attributes, which key paths identify, of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:_:)`](transformingattributes(____________)-3i7ac~feae49.md) — Returns an attributed string created by calling a closure that transforms five attributes of a source attributed string.
- [`transformingAttributes(_:_:_:_:_:_:)`](transformingattributes(____________)-9hppo~b23fc1.md) — Returns an attributed string created by calling a closure that transforms five attributes, which key paths identify, of a source attributed string.
- [`AttributedString.SingleAttributeTransformer`](singleattributetransformer.md) — A type that transforms an attribute by altering its range or value, or by replacing it entirely.
