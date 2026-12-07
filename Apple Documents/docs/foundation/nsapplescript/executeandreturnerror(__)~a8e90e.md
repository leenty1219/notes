---
title: "executeAndReturnError(_:)"
path: /documentation/foundation/nsapplescript/executeandreturnerror(_:)
url: https://developer.apple.com/documentation/foundation/nsapplescript/executeandreturnerror(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# executeAndReturnError(_:)

*Instance Method*

Executes the receiver, compiling it first if it is not already compiled.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func executeAndReturnError(_ errorInfo: AutoreleasingUnsafeMutablePointer<NSDictionary?>?) -> NSAppleEventDescriptor
```

## Parameters

- `errorInfo`: On return, if an error occurs, a pointer to an error information dictionary.

## Return Value

The result of executing the event, or `nil` if an error occurs.

## Discussion

Any changes to property values caused by executing the script do not persist.

## See Also

### Compiling and Executing a Script

- [`compileAndReturnError(_:)`](compileandreturnerror(__)~389d56.md) — Compiles the receiver, if it is not already compiled.
- [`executeAppleEvent(_:error:)`](executeappleevent(__error_)~f73f8d.md) — Executes an Apple event in the context of the receiver, as a means of allowing the application to invoke a handler in the script.
