---
title: "NSUserUnixTask"
path: /documentation/foundation/nsuserunixtask
url: https://developer.apple.com/documentation/foundation/nsuserunixtask
kind: class
module: Foundation
platforms: "macOS 10.8+"
---

# NSUserUnixTask

*Class*

An object that executes unix applications.

**Availability:** macOS 10.8+

```swift
class NSUserUnixTask
```

## Overview

The [`NSUserUnixTask`](nsuserunixtask.md) class is intended to run unix applications, typically a shell script, from your application. It is intended to execute user-supplied scripts, and will execute them outside of the application’s sandbox, if any.

The class is not intended to execute scripts built into an application; for that, use one of the [`Process`](process.md), [`NSAppleScript`](nsapplescript.md), or [`AMWorkflow`](../automator/amworkflow.md) classes.  If the application is sandboxed, then the script must be in the [`FileManager.SearchPathDirectory.applicationScriptsDirectory`](filemanager/searchpathdirectory/applicationscriptsdirectory.md) folder.  A sandboxed application may read from, but not write to, this folder.

If you simply need to execute unix scripts without regard to input or output, use [`NSUserScriptTask`](nsuserscripttask.md), which can execute any of the specific types.  If you need specific control over the input to, or output from, or the error stream of the script, use this class.

## Topics

### Executing the Unix Script

- [`execute(withArguments:completionHandler:)`](nsuserunixtask/execute(witharguments_completionhandler_)~5136a2.md) — Execute the unix script with the specified arguments.

### Standard Unix Streams

- [`standardError`](nsuserunixtask/standarderror.md) — The standard error stream.
- [`standardInput`](nsuserunixtask/standardinput.md) — The standard input stream.
- [`standardOutput`](nsuserunixtask/standardoutput.md) — The standard output stream.

### Constants

- [`NSUserUnixTask.CompletionHandler`](nsuserunixtask/completionhandler.md) — Implement this block to retrieve an error from the Unix scripted executed by [`execute(withArguments:completionHandler:)`](nsuserunixtask/execute(witharguments_completionhandler_)~5136a2.md).

## Relationships

### Inherits From

- [`NSUserScriptTask`](nsuserscripttask.md) — An object that executes scripts.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scripts and External Tasks

- [`Process`](process.md) — An object that represents a subprocess of the current process.
- [`NSUserScriptTask`](nsuserscripttask.md) — An object that executes scripts.
- [`NSUserAppleScriptTask`](nsuserapplescripttask.md) — An object that executes AppleScript scripts.
- [`NSUserAutomatorTask`](nsuserautomatortask.md) — An object that executes Automator workflows.
