---
title: "NSException"
path: /documentation/foundation/nsexception
url: https://developer.apple.com/documentation/foundation/nsexception
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSException

*Class*

An object that represents a special condition that interrupts the normal flow of program execution.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSException
```

## Overview

Use [`NSException`](nsexception.md) to implement exception handling. An exception is a special condition that interrupts the normal flow of program execution. Each application can interrupt the program for different reasons. For example, one application might interpret saving a file in a directory that is write-protected as an exception. In this sense, the exception is equivalent to an error. Another application might interpret the user’s key-press (for example, Control-C) as an exception: an indication that a long-running process should abort.

## Topics

### Creating and Raising an NSException Object

- [`raise(_:format:arguments:)`](nsexception/raise(__format_arguments_)~cee129.md) — Creates and raises an exception with the specified name, reason, and arguments.
- [`init(name:reason:userInfo:)`](nsexception/init(name_reason_userinfo_)~88c741.md) — Initializes and returns a newly allocated exception object.
- [`raise()`](nsexception/raise().md) — Raises the receiver, causing program flow to jump to the local exception handler.

### Querying an NSException Object

- [`name`](nsexception/name-swift.property.md) — A string used to uniquely identify the receiver.
- [`reason`](nsexception/reason-swift.property.md) — A string containing a “human-readable” reason for the receiver.
- [`userInfo`](nsexception/userinfo-swift.property.md) — A dictionary containing application-specific data pertaining to the receiver.

### Getting Exception Stack Frames

- [`callStackReturnAddresses`](nsexception/callstackreturnaddresses.md) — The call return addresses related to a raised exception.
- [`callStackSymbols`](nsexception/callstacksymbols.md) — An array containing the current call stack symbols.

### Related Types

- [`NSUncaughtExceptionHandler`](nsuncaughtexceptionhandler.md) — The type for uncaught exception handler functions.
- [`NSExceptionName`](nsexceptionname.md)

### Functions

- [`NSGetUncaughtExceptionHandler()`](nsgetuncaughtexceptionhandler().md) — Returns the top-level error handler.
- [`NSSetUncaughtExceptionHandler(_:)`](nssetuncaughtexceptionhandler(__)~752eb0.md) — Changes the top-level error handler.

### Initializers

- [`init(coder:)`](nsexception/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
