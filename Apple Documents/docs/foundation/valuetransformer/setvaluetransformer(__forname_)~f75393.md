---
title: "setValueTransformer(_:forName:)"
path: /documentation/foundation/valuetransformer/setvaluetransformer(_:forname:)
url: https://developer.apple.com/documentation/foundation/valuetransformer/setvaluetransformer(_:forname:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValueTransformer(_:forName:)

*Type Method*

Registers the provided value transformer with a given identifier.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func setValueTransformer(_ transformer: ValueTransformer?, forName name: NSValueTransformerName)
```

## Parameters

- `transformer`: The transformer to register.
- `name`: The name for `transformer`.

## See Also

### Related Documentation

- [Value Transformer Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ValueTransformers/ValueTransformers.html#//apple_ref/doc/uid/10000175i)

### Using the Name-Based Registry

- [`init(forName:)`](init(forname_)~9cf431.md) — Returns the value transformer identified by a given identifier.
- [`valueTransformerNames()`](valuetransformernames().md) — Returns an array of all the registered value transformers.
- [`NSValueTransformerName`](../nsvaluetransformername.md) — Named value transformers defined by `NSValueTransformer`.
