---
title: "NSUserScriptTask"
path: /documentation/foundation/nsuserscripttask
url: https://developer.apple.com/documentation/foundation/nsuserscripttask
kind: class
module: Foundation
platforms: "macOS 10.8+"
---

# NSUserScriptTask

*Class*

An object that executes scripts.

**Availability:** macOS 10.8+

```swift
class NSUserScriptTask
```

## Overview

The [`NSUserScriptTask`](nsuserscripttask.md) class is able to run all the scripts normally run by the one of its subclasses, however it ignores the results. It is intended to execute user-supplied scripts and will execute them outside of the application’s sandbox, if any.

If you need to execute scripts and get the input and output information use the [`NSUserUnixTask`](nsuserunixtask.md), [`NSUserAppleScriptTask`](nsuserapplescripttask.md), and [`NSUserAutomatorTask`](nsuserautomatortask.md) sub classes.

## Topics

### Specifying the Script

- [`init(url:)`](nsuserscripttask/init(url_)-2qgls~e8bb11.md) — Return a user script task instance given a URL for a script file.
- [`scriptURL`](nsuserscripttask/scripturl.md) — The URL of the script file.

### Executing the User Script

- [`execute(completionHandler:)`](nsuserscripttask/execute(completionhandler_)~a722d1.md) — Executes the script with no input and ignoring any result.

### Constants

- [`NSUserScriptTask.CompletionHandler`](nsuserscripttask/completionhandler.md) — Implement this block to retrieve the error of the script executed by [`execute(completionHandler:)`](nsuserscripttask/execute(completionhandler_)~a722d1.md).

### Initializers

- [`init(URL:)`](nsuserscripttask/init(url_)-3l6en~934bde.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSUserAppleScriptTask`](nsuserapplescripttask.md) — An object that executes AppleScript scripts.
- [`NSUserAutomatorTask`](nsuserautomatortask.md) — An object that executes Automator workflows.
- [`NSUserUnixTask`](nsuserunixtask.md) — An object that executes unix applications.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Scripts and External Tasks

- [`Process`](process.md) — An object that represents a subprocess of the current process.
- [`NSUserAppleScriptTask`](nsuserapplescripttask.md) — An object that executes AppleScript scripts.
- [`NSUserAutomatorTask`](nsuserautomatortask.md) — An object that executes Automator workflows.
- [`NSUserUnixTask`](nsuserunixtask.md) — An object that executes unix applications.
