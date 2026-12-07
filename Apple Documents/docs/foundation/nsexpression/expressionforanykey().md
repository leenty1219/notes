---
title: "expressionForAnyKey()"
path: /documentation/foundation/nsexpression/expressionforanykey()
url: https://developer.apple.com/documentation/foundation/nsexpression/expressionforanykey()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expressionForAnyKey()

*Type Method*

Creates an expression that represents any key for a Spotlight query.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func expressionForAnyKey() -> NSExpression
```

## Return Value

A new expression that represents any key for a Spotlight query.

## See Also

### Creating an Expression for a Value

- [`init(forConstantValue:)`](init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`expressionForEvaluatedObject()`](expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forKeyPath:)`](init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forVariable:)`](init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`init(forKeyPath:)`](init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
