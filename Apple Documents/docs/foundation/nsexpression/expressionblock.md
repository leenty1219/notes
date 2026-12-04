---
title: "expressionBlock"
path: /documentation/foundation/nsexpression/expressionblock
url: https://developer.apple.com/documentation/foundation/nsexpression/expressionblock
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expressionBlock

*Instance Property*

The block that executes to evaluate the expression.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var expressionBlock: (Any?, [NSExpression], NSMutableDictionary?) -> Any { get }
```

## See Also

### Related Documentation

- [`init(block:arguments:)`](init(block_arguments_)~eaffc9.md) — Creates an expression object that uses the block for evaluating objects.
