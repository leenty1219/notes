---
title: "init(forKeyPath:)"
path: /documentation/foundation/nsexpression/init(forkeypath:)-1aqf5
url: https://developer.apple.com/documentation/foundation/nsexpression/init(forkeypath:)-1aqf5
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forKeyPath:)

*Initializer*

Creates an expression that invokes the value function with a specified key path.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forKeyPath keyPath: String)
```

## Parameters

- `keyPath`: The key path that the new expression should evaluate.

## Return Value

A new expression that invokes [`value(forKeyPath:)`](../../objectivec/nsobject-swift.class/value(forkeypath_)~9103f5.md) with `keyPath`.

## See Also

### Creating an Expression for a Value

- [`init(forConstantValue:)`](init(forconstantvalue_)~3faa77.md) — Creates an expression that represents a specified constant value.
- [`expressionForEvaluatedObject()`](expressionforevaluatedobject().md) — Creates an expression that represents the object you’re evaluating.
- [`init(forVariable:)`](init(forvariable_)~af43cf.md) — Creates an expression that extracts a value from the variable bindings dictionary for a specified key.
- [`init(forKeyPath:)`](init(forkeypath_)-98by~2c750b.md) — Creates an expression using a key path you specify.
- [`expressionForAnyKey()`](expressionforanykey().md) — Creates an expression that represents any key for a Spotlight query.
