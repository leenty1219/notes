---
title: "invokeDefaultMethod(withArguments:)"
path: /documentation/objectivec/nsobject-swift.class/invokedefaultmethod(witharguments:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/invokedefaultmethod(witharguments:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.4+"
---

# invokeDefaultMethod(withArguments:)

*Instance Method*

Executes when a script attempts to invoke a method on an exposed object directly.

**Availability:** macOS 10.4+

```swift
func invokeDefaultMethod(withArguments arguments: [Any]!) -> Any!
```

## Parameters

- `arguments`: The arguments to be passed to the default method.

## Return Value

The result of invoking the default method.

## See Also

### Invoking methods

- [`invokeUndefinedMethod(fromWebScript:withArguments:)`](invokeundefinedmethod(fromwebscript_witharguments_)~635ea2.md) — Handles undefined method invocation from the scripting environment.
