---
title: "suspendExecution()"
path: /documentation/foundation/nsscriptcommand/suspendexecution()
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/suspendexecution()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# suspendExecution()

*Instance Method*

Suspends the execution of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func suspendExecution()
```

## Discussion

Suspends the execution of the receiver only if the receiver is being executed in the current thread by Cocoa scripting’s built-in Apple event handling (that is, the receiver would be returned by `[NSScriptCommand currentCommand]`)—otherwise, does nothing. A matching invocation of [`resumeExecution(withResult:)`](resumeexecution(withresult_)~281bb0.md) must be made.

> **Important**
>
>  The script command handler that is being executed when this method is invoked must return before the subsequent invocation of [`resumeExecution(withResult:)`](resumeexecution(withresult_)~281bb0.md). That is, it is not valid to suspend a command’s execution and then resume it immediately.

Another command can execute while a command is suspended.

## See Also

### Suspending and resuming commands

- [`resumeExecution(withResult:)`](resumeexecution(withresult_)~281bb0.md) — If a successful, unmatched, invocation of [`suspendExecution()`](suspendexecution().md) has been made, resume the execution of the command.
