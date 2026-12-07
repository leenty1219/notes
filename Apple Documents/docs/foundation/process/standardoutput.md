---
title: "standardOutput"
path: /documentation/foundation/process/standardoutput
url: https://developer.apple.com/documentation/foundation/process/standardoutput
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# standardOutput

*Instance Property*

The standard output for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var standardOutput: Any? { get set }
```

## Parameters

- `file`: The standard output for the receiver, which can be either an [`FileHandle`](../filehandle.md) or an [`Pipe`](../pipe.md) object.

## Discussion

If `file` is an `NSPipe` object, launching the receiver automatically closes the write end of the pipe in the current task. Don’t create a handle for the pipe and pass that as the argument, or the write end of the pipe won’t be closed automatically.

If this method isn’t used, the standard output is inherited from the process that created the receiver. This method raises an `NSInvalidArgumentException` if the system has lauched the receiver.

## See Also

### Configuring a process

- [`arguments`](arguments.md) — The command arguments that the system uses to launch the executable.
- [`currentDirectoryURL`](currentdirectoryurl.md) — The current directory for the receiver.
- [`environment`](environment.md) — The environment for the receiver.
- [`executableURL`](executableurl.md) — The receiver’s executable.
- [`qualityOfService`](qualityofservice.md) — The default quality of service level the system applies to operations the task executes.
- [`standardError`](standarderror.md) — The standard error for the receiver.
- [`standardInput`](standardinput.md) — The standard input for the receiver.
