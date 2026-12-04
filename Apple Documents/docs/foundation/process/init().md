---
title: "init()"
path: /documentation/foundation/process/init()
url: https://developer.apple.com/documentation/foundation/process/init()
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init()

*Initializer*

Returns an initialized process object with the environment of the current process.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init()
```

## Return Value

An initialized process object with the environment of the current process.

## Discussion

If you need to modify the environment of a process, use alloc and init, and then set up the environment before launching the new process. Otherwise, just use the class method [`run(_:arguments:terminationHandler:)`](run(__arguments_terminationhandler_)~003cd4.md) to create and run the process.

## See Also

### Creating and initializing a process

- [`run(_:arguments:terminationHandler:)`](run(__arguments_terminationhandler_)~003cd4.md) — Creates and runs a task with a specified executable and arguments.
