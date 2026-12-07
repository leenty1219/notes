---
title: "run(_:arguments:terminationHandler:)"
path: /documentation/foundation/process/run(_:arguments:terminationhandler:)
url: https://developer.apple.com/documentation/foundation/process/run(_:arguments:terminationhandler:)
kind: method
module: Foundation
platforms: "macOS 10.13+"
---

# run(_:arguments:terminationHandler:)

*Type Method*

Creates and runs a task with a specified executable and arguments.

**Availability:** macOS 10.13+

```swift
class func run(_ url: URL, arguments: [String], terminationHandler: (@Sendable (Process) -> Void)? = nil) throws -> Process
```

## Parameters

- `url`: The URL for the executable.
- `arguments`: An array of `NSString` objects that supplies the arguments to the task. If `arguments` is `nil`, the system raises an `NSInvalidArgumentException`.
- `terminationHandler`: The system invokes this completion block when the task has completed.

## Return Value

An initialized `NSTask` object with the environment of the current process.

## See Also

### Creating and initializing a process

- [`init()`](init().md) — Returns an initialized process object with the environment of the current process.
