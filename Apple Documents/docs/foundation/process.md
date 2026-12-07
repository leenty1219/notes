---
title: "Process"
path: /documentation/foundation/process
url: https://developer.apple.com/documentation/foundation/process
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# Process

*Class*

An object that represents a subprocess of the current process.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class Process
```

## Overview

Using this class, your program can run another program as a subprocess and monitor that program’s execution. Unlike [`Thread`](thread.md), it doesn’t share memory space with the process that creates it.

A process operates within an environment defined by the current values for several items: the current directory, standard input, standard output, standard error, and the values of any environment variables, inheriting its environment from the process that launches it. If there are any environment variables that should be different for the subprocess (for example, if the current directory needs to change), change it in the instance after initialization, before your app launches it. Your app can’t change a process’s environment while it’s running.

You can only run the subprocess once per instance. Subsequent attempts raise an error.

> **Important**
>
>  In a sandboxed app, child processes you create with this class inherit the sandbox of the parent app. Instead, write helper apps as XPC Services because it allows you to specify different sandbox entitlements for helper apps. For more information, see [Daemons and Services Programming Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/Introduction.html#//apple_ref/doc/uid/10000172i) and [`XPC`](../xpc.md).

## Topics

### Creating and initializing a process

- [`run(_:arguments:terminationHandler:)`](process/run(__arguments_terminationhandler_)~003cd4.md) — Creates and runs a task with a specified executable and arguments.
- [`init()`](process/init().md) — Returns an initialized process object with the environment of the current process.

### Returning information

- [`processIdentifier`](process/processidentifier.md) — The receiver’s process identifier.

### Running and stopping

- [`run()`](process/run().md) — Runs the process with the current environment.
- [`interrupt()`](process/interrupt().md) — Sends an interrupt signal to the receiver and all of its subtasks.
- [`resume()`](process/resume().md) — Resumes execution of a suspended task.
- [`suspend()`](process/suspend().md) — Suspends execution of the receiver task.
- [`terminate()`](process/terminate().md) — Sends a terminate signal to the receiver and all of its subtasks.
- [`waitUntilExit()`](process/waituntilexit().md) — Blocks the process until the receiver is finished.

### Querying the process state

- [`isRunning`](process/isrunning.md) — A status that indicates whether the receiver is still running.
- [`terminationStatus`](process/terminationstatus.md) — The exit status the receiver’s executable returns.
- [`terminationReason`](process/terminationreason-swift.property.md) — The reason the system terminated the task.

### Configuring a process

- [`arguments`](process/arguments.md) — The command arguments that the system uses to launch the executable.
- [`currentDirectoryURL`](process/currentdirectoryurl.md) — The current directory for the receiver.
- [`environment`](process/environment.md) — The environment for the receiver.
- [`executableURL`](process/executableurl.md) — The receiver’s executable.
- [`qualityOfService`](process/qualityofservice.md) — The default quality of service level the system applies to operations the task executes.
- [`standardError`](process/standarderror.md) — The standard error for the receiver.
- [`standardInput`](process/standardinput.md) — The standard input for the receiver.
- [`standardOutput`](process/standardoutput.md) — The standard output for the receiver.

### Working with termination handlers

- [`terminationHandler`](process/terminationhandler.md) — A completion block the system invokes when the task completes.

### Working with constants

- [`Process.TerminationReason`](process/terminationreason-swift.enum.md) — Constants that specify the termination reason values that the system returns.
- [`QualityOfService`](qualityofservice.md) — Constants that indicate the nature and importance of work to the system.

### Working with notifications

- [`didTerminateNotification`](process/didterminatenotification.md) — Posted when the task has stopped execution.

### Working with notification messages

- [`Process.DidTerminateMessage`](process/didterminatemessage.md) — A message the system sends when a task stops operation.

### Deprecated

- [`launchedProcess(launchPath:arguments:)`](process/launchedprocess(launchpath_arguments_)~e9602f.md) — Creates and launches a task with a specified executable and arguments. *(deprecated)*
- [`currentDirectoryPath`](process/currentdirectorypath.md) — Sets the current directory for the receiver. *(deprecated)*
- [`launchPath`](process/launchpath.md) — Sets the receiver’s executable. *(deprecated)*
- [`launch()`](process/launch().md) — Launches the task represented by the receiver. *(deprecated)*

### Instance Properties

- [`launchRequirement`](process/launchrequirement.md)
- [`launchRequirementData`](process/launchrequirementdata.md) — The launch requirement data for the receiver.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

- [`NSUserScriptTask`](nsuserscripttask.md) — An object that executes scripts.
- [`NSUserAppleScriptTask`](nsuserapplescripttask.md) — An object that executes AppleScript scripts.
- [`NSUserAutomatorTask`](nsuserautomatortask.md) — An object that executes Automator workflows.
- [`NSUserUnixTask`](nsuserunixtask.md) — An object that executes unix applications.
