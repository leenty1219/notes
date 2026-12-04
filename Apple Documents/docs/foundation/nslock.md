---
title: "NSLock"
path: /documentation/foundation/nslock
url: https://developer.apple.com/documentation/foundation/nslock
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLock

*Class*

An object that coordinates the operation of multiple threads of execution within the same application.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSLock
```

## Overview

An [`NSLock`](nslock.md) object can be used to mediate access to an application’s global data or to protect a critical section of code, allowing it to run atomically.

> **Warning**
>
>  The [`NSLock`](nslock.md) class uses POSIX threads to implement its locking behavior. When sending an unlock message to an [`NSLock`](nslock.md) object, you must be sure that message is sent from the same thread that sent the initial lock message. Unlocking a lock from a different thread can result in undefined behavior.

You should not use this class to implement a recursive lock. Calling the `lock` method twice on the same thread will lock up your thread permanently. Use the [`NSRecursiveLock`](nsrecursivelock.md) class to implement recursive locks instead.

Unlocking a lock that is not locked is considered a programmer error and should be fixed in your code. The [`NSLock`](nslock.md) class reports such errors by printing an error message to the console when they occur.

## Topics

### Acquiring a Lock

- [`lock(before:)`](nslock/lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a given time and returns a Boolean value indicating whether the attempt was successful.
- [`try()`](nslock/try().md) — Attempts to acquire a lock and immediately returns a Boolean value that indicates whether the attempt was successful.

### Naming the Lock

- [`name`](nslock/name.md) — The name associated with the receiver.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSLocking`](nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Threads and Locking

- [`Thread`](thread.md) — A thread of execution.
- [`NSLocking`](nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSRecursiveLock`](nsrecursivelock.md) — A lock that may be acquired multiple times by the same thread without causing a deadlock.
- [`NSDistributedLock`](nsdistributedlock.md) — A lock that multiple applications on multiple hosts can use to restrict access to some shared resource, such as a file.
- [`NSConditionLock`](nsconditionlock.md) — A lock that can be associated with specific, user-defined conditions.
- [`NSCondition`](nscondition.md) — A condition variable whose semantics follow those used for POSIX-style conditions.
