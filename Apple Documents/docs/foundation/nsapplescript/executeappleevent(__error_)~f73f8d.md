---
title: "executeAppleEvent(_:error:)"
path: /documentation/foundation/nsapplescript/executeappleevent(_:error:)
url: https://developer.apple.com/documentation/foundation/nsapplescript/executeappleevent(_:error:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# executeAppleEvent(_:error:)

*Instance Method*

Executes an Apple event in the context of the receiver, as a means of allowing the application to invoke a handler in the script.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func executeAppleEvent(_ event: NSAppleEventDescriptor, error errorInfo: AutoreleasingUnsafeMutablePointer<NSDictionary?>?) -> NSAppleEventDescriptor
```

## Parameters

- `event`: The Apple event to execute.
- `errorInfo`: On return, if an error occurs, a pointer to an error information dictionary.

## Return Value

The result of executing the event, or `nil` if an error occurs.

## Discussion

Compiles the receiver before executing it if it is not already compiled.

> **Important**
>
>  You cannot use this method to send Apple events to other applications.

## See Also

### Compiling and Executing a Script

- [`compileAndReturnError(_:)`](compileandreturnerror(__)~389d56.md) — Compiles the receiver, if it is not already compiled.
- [`executeAndReturnError(_:)`](executeandreturnerror(__)~a8e90e.md) — Executes the receiver, compiling it first if it is not already compiled.
