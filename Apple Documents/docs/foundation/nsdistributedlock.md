---
title: "NSDistributedLock"
path: /documentation/foundation/nsdistributedlock
url: https://developer.apple.com/documentation/foundation/nsdistributedlock
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSDistributedLock

*Class*

A lock that multiple applications on multiple hosts can use to restrict access to some shared resource, such as a file.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSDistributedLock
```

## Overview

The lock is implemented by an entry (such as a file or directory) in the file system. For multiple applications to use an [`NSDistributedLock`](nsdistributedlock.md) object to coordinate their activities, the lock must be writable on a file system accessible to all hosts on which the applications might be running.

Use the [`try()`](nsdistributedlock/try().md) method to attempt to acquire a lock. You should generally use the [`unlock()`](nsdistributedlock/unlock().md) method to release the lock rather than [`break()`](nsdistributedlock/break().md).

[`NSDistributedLock`](nsdistributedlock.md) doesn’t conform to the [`NSLocking`](nslocking.md) protocol, nor does it have a `lock` method. The protocol’s [`lock()`](nslocking/lock().md) method is intended to block the execution of the thread until successful. For an [`NSDistributedLock`](nsdistributedlock.md) object, this could mean polling the file system at some predetermined rate. A better solution is to provide the [`try()`](nsdistributedlock/try().md) method and let you determine the polling frequency that makes sense for your application.

## Topics

### Creating an NSDistributedLock

- [`init(path:)`](nsdistributedlock/init(path_)~ff8356.md) — Initializes an `NSDistributedLock` object to use as the lock the file-system entry specified by a given path.

### Acquiring a Lock

- [`try()`](nsdistributedlock/try().md) — Attempts to acquire the receiver and immediately returns a Boolean value that indicates whether the attempt was successful.

### Relinquishing a Lock

- [`break()`](nsdistributedlock/break().md) — Forces the lock to be relinquished.
- [`unlock()`](nsdistributedlock/unlock().md) — Relinquishes the receiver.

### Getting Lock Information

- [`lockDate`](nsdistributedlock/lockdate.md) — Returns the time the receiver was acquired by any of the `NSDistributedLock` objects using the same path.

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

### Threads and Locking

- [`Thread`](thread.md) — A thread of execution.
- [`NSLocking`](nslocking.md) — The elementary methods adopted by classes that define lock objects.
- [`NSLock`](nslock.md) — An object that coordinates the operation of multiple threads of execution within the same application.
- [`NSRecursiveLock`](nsrecursivelock.md) — A lock that may be acquired multiple times by the same thread without causing a deadlock.
- [`NSConditionLock`](nsconditionlock.md) — A lock that can be associated with specific, user-defined conditions.
- [`NSCondition`](nscondition.md) — A condition variable whose semantics follow those used for POSIX-style conditions.
