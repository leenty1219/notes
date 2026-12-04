---
title: "launch()"
path: /documentation/foundation/process/launch()
url: https://developer.apple.com/documentation/foundation/process/launch()
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# launch()

*Instance Method*

Launches the task represented by the receiver.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
func launch()
```

## Discussion

Raises an `NSInvalidArgumentException` if the launch path has not been set or is invalid or if it fails to create a process.

## See Also

### Related Documentation

- [`waitUntilExit()`](waituntilexit().md) — Blocks the process until the receiver is finished.
- [`terminate()`](terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.

### Deprecated

- [`launchedProcess(launchPath:arguments:)`](launchedprocess(launchpath_arguments_)~e9602f.md) — Creates and launches a task with a specified executable and arguments. *(deprecated)*
- [`currentDirectoryPath`](currentdirectorypath.md) — Sets the current directory for the receiver. *(deprecated)*
- [`launchPath`](launchpath.md) — Sets the receiver’s executable. *(deprecated)*
