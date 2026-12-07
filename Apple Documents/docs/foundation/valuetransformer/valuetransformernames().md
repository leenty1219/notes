---
title: "valueTransformerNames()"
path: /documentation/foundation/valuetransformer/valuetransformernames()
url: https://developer.apple.com/documentation/foundation/valuetransformer/valuetransformernames()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# valueTransformerNames()

*Type Method*

Returns an array of all the registered value transformers.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func valueTransformerNames() -> [NSValueTransformerName]
```

## Return Value

An array of all the registered value transformers.

## See Also

### Using the Name-Based Registry

- [`setValueTransformer(_:forName:)`](setvaluetransformer(__forname_)~f75393.md) — Registers the provided value transformer with a given identifier.
- [`init(forName:)`](init(forname_)~9cf431.md) — Returns the value transformer identified by a given identifier.
- [`NSValueTransformerName`](../nsvaluetransformername.md) — Named value transformers defined by `NSValueTransformer`.
