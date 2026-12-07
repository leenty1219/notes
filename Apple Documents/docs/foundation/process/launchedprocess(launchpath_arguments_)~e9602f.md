---
title: "launchedProcess(launchPath:arguments:)"
path: /documentation/foundation/process/launchedprocess(launchpath:arguments:)
url: https://developer.apple.com/documentation/foundation/process/launchedprocess(launchpath:arguments:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 27.2)"
---

# launchedProcess(launchPath:arguments:)

*Type Method*

Creates and launches a task with a specified executable and arguments.

**Availability:** macOS 10.0+ (deprecated 27.2)

```swift
class func launchedProcess(launchPath path: String, arguments: [String]) -> Process
```

## Parameters

- `path`: The path to the executable.
- `arguments`: An array of `NSString` objects that supplies the arguments to the task. If `arguments` is `nil`, an `NSInvalidArgumentException` is raised.

## Return Value

An initialized `NSTask` object with the supplied `arguments`.

## Discussion

The task inherits its environment from the process that invokes this method.

The `NSTask` object converts both `path` and the strings in `arguments` to appropriate C-style strings (using [`fileSystemRepresentation`](../nsstring/filesystemrepresentation.md)) before passing them to the task via `argv[])` . The strings in `arguments` don’t undergo shell expansion, so you don’t need to do special quoting, and shell variables, such as `$PWD`, aren’t resolved.

## See Also

### Related Documentation

- [`init()`](init().md) — Returns an initialized process object with the environment of the current process.

### Deprecated

- [`currentDirectoryPath`](currentdirectorypath.md) — Sets the current directory for the receiver. *(deprecated)*
- [`launchPath`](launchpath.md) — Sets the receiver’s executable. *(deprecated)*
- [`launch()`](launch().md) — Launches the task represented by the receiver. *(deprecated)*
