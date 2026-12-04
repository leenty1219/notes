---
title: "NSConditionLock"
path: /documentation/foundation/nsconditionlock
url: https://developer.apple.com/documentation/foundation/nsconditionlock
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSConditionLock

*Class*

A lock that can be associated with specific, user-defined conditions.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSConditionLock
```

## Overview

Using an [`NSConditionLock`](nsconditionlock.md) object, you can ensure that a thread can acquire a lock only if a certain condition is met. Once it has acquired the lock and executed the critical section of code, the thread can relinquish the lock and set the associated condition to something new. The conditions themselves are arbitrary: you define them as needed for your application.

## Topics

### Initializing an NSConditionLock Object

- [`init(condition:)`](nsconditionlock/init(condition_)~5228f9.md) — Initializes a newly allocated `NSConditionLock` object and sets its condition.

### Accessing the Condition

- [`condition`](nsconditionlock/condition.md) — The condition associated with the receiver.

### Acquiring and Releasing a Lock

- [`lock(before:)`](nsconditionlock/lock(before_)~9aa4d2.md) — Attempts to acquire a lock before a specified moment in time.
- [`lock(whenCondition:)`](nsconditionlock/lock(whencondition_)~ef47de.md) — Attempts to acquire a lock.
- [`lock(whenCondition:before:)`](nsconditionlock/lock(whencondition_before_)~3d3a85.md) — Attempts to acquire a lock before a specified moment in time.
- [`try()`](nsconditionlock/try().md) — Attempts to acquire a lock without regard to the receiver’s condition.
- [`tryLock(whenCondition:)`](nsconditionlock/trylock(whencondition_)~606f74.md) — Attempts to acquire a lock if the receiver’s condition is equal to the specified condition.
- [`unlock(withCondition:)`](nsconditionlock/unlock(withcondition_)~41607c.md) — Relinquishes the lock and sets the receiver’s condition.

### Identifying the Condition Lock

- [`name`](nsconditionlock/name.md) — The name associated with the receiver.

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
- [`NSRecursiveLock`](nsrecursivelock.md) — A lock that may be acquired multiple times by the same thread without causing a deadlock.
- [`NSDistributedLock`](nsdistributedlock.md) — A lock that multiple applications on multiple hosts can use to restrict access to some shared resource, such as a file.
- [`NSCondition`](nscondition.md) — A condition variable whose semantics follow those used for POSIX-style conditions.
