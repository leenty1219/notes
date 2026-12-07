---
title: "waitUntilExit()"
path: /documentation/foundation/process/waituntilexit()
url: https://developer.apple.com/documentation/foundation/process/waituntilexit()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# waitUntilExit()

*Instance Method*

Blocks the process until the receiver is finished.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func waitUntilExit()
```

## Discussion

This method first checks to see if the receiver is still running using [`isRunning`](isrunning.md). Then it polls the current run loop using `NSDefaultRunLoopMode` until the task completes.

**Swift**

```swift
let task: NSTask = // Create and initialize a task
    task.launch()
task.waitUntilExit()
let status = task.terminationStatus
 
if status == 0 {
    print("Task succeeded.")
} else {
    print("Task failed.")
}
```

**Objective-C**

```objc
NSTask *task = // Create and initialize a task
[task launch];
[task waitUntilExit];
int status = [task terminationStatus];
 
if (status == 0) {
    NSLog(@"Task succeeded.");
} else {
    NSLog(@"Task failed.");
}
```

[`waitUntilExit()`](waituntilexit().md) does not guarantee that the [`terminationHandler`](terminationhandler.md) block has been fully executed before [`waitUntilExit()`](waituntilexit().md) returns.

## See Also

### Related Documentation

- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*

### Running and stopping

- [`run()`](run().md) — Runs the process with the current environment.
- [`interrupt()`](interrupt().md) — Sends an interrupt signal to the receiver and all of its subtasks.
- [`resume()`](resume().md) — Resumes execution of a suspended task.
- [`suspend()`](suspend().md) — Suspends execution of the receiver task.
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.
