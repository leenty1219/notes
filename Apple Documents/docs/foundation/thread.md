---
title: "Thread"
path: /documentation/foundation/thread
url: https://developer.apple.com/documentation/foundation/thread
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Thread

*Class*

A thread of execution.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Thread
```

## Overview

Use this class when you want to have an Objective-C method run in its own thread of execution. Threads are especially useful when you need to perform a lengthy task, but don’t want it to block the execution of the rest of the application. In particular, you can use threads to avoid blocking the main thread of the application, which handles user interface and event-related actions. Threads can also be used to divide a large job into several smaller jobs, which can lead to performance increases on multi-core computers.

The [`Thread`](thread.md) class supports semantics similar to those of [`Operation`](operation.md) for monitoring the runtime condition of a thread. You can use these semantics to cancel the execution of a thread or determine if the thread is still executing or has finished its task. Canceling a thread requires support from your thread code; see the description for [`cancel()`](thread/cancel().md) for more information.

### Subclassing Notes

You can subclass [`Thread`](thread.md) and override the [`main()`](thread/main().md) method to implement your thread’s main entry point. If you override [`main()`](thread/main().md), you do not need to invoke the inherited behavior by calling `super`.

## Topics

### Initializing an NSThread Object

- [`init()`](thread/init().md) — Returns an initialized `NSThread` object.
- [`init(target:selector:object:)`](thread/init(target_selector_object_)~f7e50c.md) — Returns an `NSThread` object initialized with the given arguments.

### Starting a Thread

- [`detachNewThreadSelector(_:toTarget:with:)`](thread/detachnewthreadselector(__totarget_with_)~d0d341.md) — Detaches a new thread and uses the specified selector as the thread entry point.
- [`start()`](thread/start().md) — Starts the receiver.
- [`main()`](thread/main().md) — The main entry point routine for the thread.

### Stopping a Thread

- [`sleep(until:)`](thread/sleep(until_)~c8fcce.md) — Blocks the current thread until the time specified.
- [`sleep(forTimeInterval:)`](thread/sleep(fortimeinterval_)~10d500.md) — Sleeps the thread for a given time interval.
- [`exit()`](thread/exit().md) — Terminates the current thread.
- [`cancel()`](thread/cancel().md) — Changes the cancelled state of the receiver to indicate that it should exit.

### Determining the Thread’s Execution State

- [`isExecuting`](thread/isexecuting.md) — A Boolean value that indicates whether the receiver is executing.
- [`isFinished`](thread/isfinished.md) — A Boolean value that indicates whether the receiver has finished execution.
- [`isCancelled`](thread/iscancelled.md) — A Boolean value that indicates whether the receiver is cancelled.

### Working with the Main Thread

- [`isMainThread`](thread/ismainthread-swift.type.property.md) — Returns a Boolean value that indicates whether the current thread is the main thread.
- [`isMainThread`](thread/ismainthread-swift.property.md) — A Boolean value that indicates whether the receiver is the main thread.
- [`main`](thread/main.md) — Returns the `NSThread` object representing the main thread.

### Querying the Environment

- [`isMultiThreaded()`](thread/ismultithreaded().md) — Returns whether the application is multithreaded.
- [`current`](thread/current.md) — Returns the thread object representing the current thread of execution.
- [`callStackReturnAddresses`](thread/callstackreturnaddresses.md) — Returns an array containing the call stack return addresses.
- [`callStackSymbols`](thread/callstacksymbols.md) — Returns an array containing the call stack symbols.

### Working with Thread Properties

- [`threadDictionary`](thread/threaddictionary.md) — The thread object’s dictionary.
- [`NSAssertionHandlerKey`](nsassertionhandlerkey.md) — A key with a corresponding value in the thread dictionary.
- [`name`](thread/name.md) — The name of the receiver.
- [`stackSize`](thread/stacksize.md) — The stack size of the receiver, in bytes.

### Prioritizing Thread Work

- [`qualityOfService`](thread/qualityofservice.md)
- [`QualityOfService`](qualityofservice.md) — Constants that indicate the nature and importance of work to the system.
- [`threadPriority()`](thread/threadpriority().md) — Returns the current thread’s priority.
- [`threadPriority`](thread/threadpriority.md) — The receiver’s priority
- [`setThreadPriority(_:)`](thread/setthreadpriority(__)~834b9b.md) — Sets the current thread’s priority.

### Notifications

- [`NSDidBecomeSingleThreaded`](nsnotification/name-swift.struct/nsdidbecomesinglethreaded.md) — Not implemented. *(deprecated)*
- [`NSThreadWillExit`](nsnotification/name-swift.struct/nsthreadwillexit.md) — An `NSThread` object posts this notification when it receives the [`exit()`](thread/exit().md) message, before the thread exits. Observer methods invoked to receive this notification execute in the exiting thread, before it exits. *(deprecated)*
- [`NSWillBecomeMultiThreaded`](nsnotification/name-swift.struct/nswillbecomemultithreaded.md) — Posted when the first thread is detached from the current thread. The `NSThread` class posts this notification at most once—the first time a thread is detached using [`detachNewThreadSelector(_:toTarget:with:)`](thread/detachnewthreadsel... *(deprecated)*

### Initializers

- [`init(block:)`](thread/init(block_)~91af9b.md)

### Type Methods

- [`detachNewThread(_:)`](thread/detachnewthread(__)~c67de2.md)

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

## See Also

### Threads and Locking

- [`NSLocking`](nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSLock`](nslock.md) — An object that coordinates the operation of multiple threads of execution within the same application.
- [`NSRecursiveLock`](nsrecursivelock.md) — A lock that may be acquired multiple times by the same thread without causing a deadlock.
- [`NSDistributedLock`](nsdistributedlock.md) — A lock that multiple applications on multiple hosts can use to restrict access to some shared resource, such as a file.
- [`NSConditionLock`](nsconditionlock.md) — A lock that can be associated with specific, user-defined conditions.
- [`NSCondition`](nscondition.md) — A condition variable whose semantics follow those used for POSIX-style conditions.
