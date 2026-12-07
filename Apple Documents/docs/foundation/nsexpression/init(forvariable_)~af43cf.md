---
title: "init(forVariable:)"
path: /documentation/foundation/nsexpression/init(forvariable:)
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forvariable:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forVariable:)

*Initializer*

Creates an expression that extracts a value from the variable bindings dictionary for a specified key.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forVariable string: String)
```

## Parameters

- `string`: The key for the variable to extract from the variable bindings dictionary.

## Return Value

A new expression that extracts from the variable bindings dictionary the value for the key `string`.

## See Also

### Creating an Expression for a Value

- [`init(forConstantValue:)`](init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`expressionForEvaluatedObject()`](expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forKeyPath:)`](init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forKeyPath:)`](init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
- [`expressionForAnyKey()`](expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.
