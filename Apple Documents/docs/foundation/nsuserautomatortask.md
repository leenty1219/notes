---
title: "NSUserAutomatorTask"
path: /documentation/foundation/nsuserautomatortask
url: https://developer.apple.com/documentation/foundation/nsuserautomatortask
kind: class
module: Foundation
platforms: "macOS 10.8+"
---

# NSUserAutomatorTask

*Class*

An object that executes Automator workflows.

**Availability:** macOS 10.8+

```swift
class NSUserAutomatorTask
```

## Overview

The [`NSUserAutomatorTask`](nsuserautomatortask.md) class is intended to run Automator workflows from your application. It is intended to execute user-supplied workflows, and will execute them outside of the application’s sandbox, if any.

The class is not intended to execute scripts built into an application; for that, use one of the [`Process`](process.md) or [`AMWorkflow`](../automator/amworkflow.md) classes.  If the application is sandboxed, then the script must be in the [`FileManager.SearchPathDirectory.applicationScriptsDirectory`](filemanager/searchpathdirectory/applicationscriptsdirectory.md) folder.  A sandboxed application may read from, but not write to, this folder.

If you simply need to execute scripts without regard to input or output, use [`NSUserScriptTask`](nsuserscripttask.md), which can execute any of the specific types.  If you need specific control over the input to or output from the workflow, use this class.

## Topics

### Executing Automator Tasks

- [`execute(withInput:completionHandler:)`](nsuserautomatortask/execute(withinput_completionhandler_)~927a33.md) — Execute the Automator workflow by providing it as securely coded input.
- [`variables`](nsuserautomatortask/variables.md) — The variables required by the Automator workflow.

### Constants

- [`NSUserAutomatorTask.CompletionHandler`](nsuserautomatortask/completionhandler.md) — Implement this block to retrieve the output of the Automator workflow executed by [`execute(withInput:completionHandler:)`](nsuserautomatortask/execute(withinput_completionhandler_)~927a33.md).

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
- [`NSUserUnixTask`](nsuserunixtask.md) — An object that executes unix applications.
