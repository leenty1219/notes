---
title: "currentDirectoryPath"
path: /documentation/foundation/process/currentdirectorypath
url: https://developer.apple.com/documentation/foundation/process/currentdirectorypath
kind: property
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# currentDirectoryPath

*Instance Property*

Sets the current directory for the receiver.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
var currentDirectoryPath: String { get set }
```

## Parameters

- `path`: The current directory for the task.

## Discussion

If this method isn’t used, the current directory is inherited from the process that created the receiver. This method raises an `NSInvalidArgumentException` if the receiver has already been launched.

## See Also

### Deprecated

- [`launchedProcess(launchPath:arguments:)`](launchedprocess(launchpath_arguments_)~e9602f.md) — Creates and launches a task with a specified executable and arguments. *(deprecated)*
- [`launchPath`](launchpath.md) — Sets the receiver’s executable. *(deprecated)*
- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*
