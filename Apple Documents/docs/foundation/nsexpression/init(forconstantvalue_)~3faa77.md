---
title: "init(forConstantValue:)"
path: /documentation/foundation/nsexpression/init(forconstantvalue:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forconstantvalue:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forConstantValue:)

*Initializer*

Creates an expression that represents a specified constant value.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forConstantValue obj: Any?)
```

## Parameters

- `obj`: The constant value the new expression is to represent.

## Return Value

A new expression that represents the constant value, `obj`.

## See Also

### Creating an Expression for a Value

- [`expressionForEvaluatedObject()`](expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forKeyPath:)`](init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forVariable:)`](init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`init(forKeyPath:)`](init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
- [`expressionForAnyKey()`](expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.
