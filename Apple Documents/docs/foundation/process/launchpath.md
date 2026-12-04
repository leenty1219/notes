---
title: "launchPath"
path: /documentation/foundation/process/launchpath
url: https://developer.apple.com/documentation/foundation/process/launchpath
kind: property
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# launchPath

*Instance Property*

Sets the receiver’s executable.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
var launchPath: String? { get set }
```

## Parameters

- `path`: The path to the executable.

## See Also

### Deprecated

- [`launchedProcess(launchPath:arguments:)`](launchedprocess(launchpath_arguments_)~e9602f.md) — Creates and launches a task with a specified executable and arguments. *(deprecated)*
- [`currentDirectoryPath`](currentdirectorypath.md) — Sets the current directory for the receiver. *(deprecated)*
- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*
