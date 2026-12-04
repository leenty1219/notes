---
title: "reverseTransformedValue(_:)"
path: /documentation/foundation/valuetransformer/reversetransformedvalue(_:)
url: https://developer.apple.com/documentation/foundation/valuetransformer/reversetransformedvalue(_:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# reverseTransformedValue(_:)

*Instance Method*

Returns the result of the reverse transformation of a given value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func reverseTransformedValue(_ value: Any?) -> Any?
```

## Parameters

- `value`: The value to reverse transform.

## Return Value

The reverse transformation of `value`.

## Discussion

The default implementation raises an exception if [`allowsReverseTransformation()`](allowsreversetransformation().md) returns [`false`](../../swift/false.md); otherwise it will invoke [`transformedValue(_:)`](transformedvalue(__)~35d0f9.md) with `value`.

A subclass should override this method if they require a reverse transformation that is not the same as simply reapplying the original transform (as would be the case with negation, for example). For example, if a value transformer converts a value in Fahrenheit to Celsius, this method would converts a value from Celsius to Fahrenheit.

## See Also

### Transforming Values

- [`transformedValue(_:)`](transformedvalue(__)~35d0f9.md) — Returns the result of transforming a given value.
