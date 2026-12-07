---
title: "allowsReverseTransformation()"
path: /documentation/foundation/valuetransformer/allowsreversetransformation()
url: https://developer.apple.com/documentation/foundation/valuetransformer/allowsreversetransformation()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowsReverseTransformation()

*Type Method*

Returns a Boolean value that indicates whether the receiver can reverse a transformation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func allowsReverseTransformation() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the receiver supports reverse value transformations, otherwise [`false`](../../swift/false.md).

The default is [`true`](../../swift/true.md).

## Discussion

Subclasses should override this method to return [`false`](../../swift/false.md) if they do not support reverse value transformations.

## See Also

### Getting Information About a Transformer

- [`transformedValueClass()`](transformedvalueclass().md) — Returns the class of the value returned by the receiver for a forward transformation.
