---
title: "invokeUndefinedMethod(fromWebScript:withArguments:)"
path: /documentation/objectivec/nsobject-swift.class/invokeundefinedmethod(fromwebscript:witharguments:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/invokeundefinedmethod(fromwebscript:witharguments:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# invokeUndefinedMethod(fromWebScript:withArguments:)

*Instance Method*

Handles undefined method invocation from the scripting environment.

**Availability:** macOS 10.4+

```swift
func invokeUndefinedMethod(fromWebScript name: String!, withArguments arguments: [Any]!) -> Any!
```

## Parameters

- `name`: The name of the undefined method.
- `arguments`: The arguments passed to the undefined method.

## Return Value

The result of invoking the undefined method.

## Discussion

This method is invoked when a script attempts to invoke a method not directly exported to the scripting environment. You should return the result of the invocation, converted appropriately for the scripting environment.

## See Also

### Invoking methods

- [`invokeDefaultMethod(withArguments:)`](invokedefaultmethod(witharguments_)~0cec10.md) — Executes when a script attempts to invoke a method on an exposed object directly.
