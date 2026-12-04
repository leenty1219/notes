---
title: "expressionForEvaluatedObject()"
path: /documentation/foundation/nsexpression/expressionforevaluatedobject()
url: https://developer.apple.com/documentation/foundation/nsexpression/expressionforevaluatedobject()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# expressionForEvaluatedObject()

*Type Method*

Creates an expression that represents the object you’re evaluating.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func expressionForEvaluatedObject() -> NSExpression
```

## Return Value

A new expression that represents the object being evaluated.

## See Also

### Creating an Expression for a Value

- [`init(forConstantValue:)`](init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`init(forKeyPath:)`](init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forVariable:)`](init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`init(forKeyPath:)`](init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
- [`expressionForAnyKey()`](expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.
