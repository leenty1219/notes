---
title: "NSRecursiveLock"
path: /documentation/foundation/nsrecursivelock
url: https://developer.apple.com/documentation/foundation/nsrecursivelock
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRecursiveLock

*Class*

A lock that may be acquired multiple times by the same thread without causing a deadlock.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSRecursiveLock
```

## Overview

[`NSRecursiveLock`](nsrecursivelock.md) defines a lock that may be acquired multiple times by the same thread without causing a deadlock, a situation where a thread is permanently blocked waiting for itself to relinquish a lock. While the locking thread has one or more locks, all other threads are prevented from accessing the code protected by the lock.

## Topics

### Acquiring a Lock

- [`lock(before:)`](nsrecursivelock/lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a given date.
- [`try()`](nsrecursivelock/try().md) — Attempts to acquire a lock, and immediately returns a Boolean value that indicates whether the attempt was successful.

### Naming the Lock

- [`name`](nsrecursivelock/name.md) — The name associated with the receiver.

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
- [`NSLock`](nslock.md) — An object that coordinates the operation of multiple threads of execution within the same application.
- [`NSDistributedLock`](nsdistributedlock.md) — A lock that multiple applications on multiple hosts can use to restrict access to some shared resource, such as a file.
- [`NSConditionLock`](nsconditionlock.md) — A lock that can be associated with specific, user-defined conditions.
- [`NSCondition`](nscondition.md) — A condition variable whose semantics follow those used for POSIX-style conditions.
