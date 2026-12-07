---
title: "init(forKeyPath:)"
path: /documentation/foundation/nsexpression/init(forkeypath:)-98by
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forkeypath:)-98by
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forKeyPath:)

*Initializer*

Creates an expression using a key path you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init<Root, Value>(forKeyPath keyPath: KeyPath<Root, Value>)
```

## Parameters

- `keyPath`: The key path that the new expression evaluates.

## See Also

### Creating an Expression for a Value

- [`init(forConstantValue:)`](init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`expressionForEvaluatedObject()`](expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forKeyPath:)`](init(forkeypath_)-1aqf5~9bffc3.md) — Creates an expression that invokes the value function with a specified key path.
- [`init(forVariable:)`](init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`expressionForAnyKey()`](expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.
