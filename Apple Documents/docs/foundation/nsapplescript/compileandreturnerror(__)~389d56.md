---
title: "compileAndReturnError(_:)"
path: /documentation/foundation/nsapplescript/compileandreturnerror(_:)
url: https://developer.apple.com/documentation/foundation/nsapplescript/compileandreturnerror(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# compileAndReturnError(_:)

*Instance Method*

Compiles the receiver, if it is not already compiled.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func compileAndReturnError(_ errorInfo: AutoreleasingUnsafeMutablePointer<NSDictionary?>?) -> Bool
```

## Parameters

- `errorInfo`: On return, if an error occurs, a pointer to an error information dictionary.

## Return Value

[`true`](../../swift/true.md) for success or if the script was already compiled, [`false`](../../swift/false.md) otherwise.

## See Also

### Compiling and Executing a Script

- [`executeAndReturnError(_:)`](executeandreturnerror(__)~a8e90e.md) — Executes the receiver, compiling it first if it is not already compiled.
- [`executeAppleEvent(_:error:)`](executeappleevent(__error_)~f73f8d.md) — Executes an Apple event in the context of the receiver, as a means of allowing the application to invoke a handler in the script.
