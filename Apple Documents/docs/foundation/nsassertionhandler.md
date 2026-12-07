---
title: "NSAssertionHandler"
path: /documentation/foundation/nsassertionhandler
url: https://developer.apple.com/documentation/foundation/nsassertionhandler
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAssertionHandler

*Class*

An object that logs an assertion to the console.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSAssertionHandler
```

## Overview

`NSAssertionHandler` objects are automatically created to handle false assertions. Assertion macros, such as `NSAssert` and `NSCAssert`, are used to evaluate a condition, and if the condition evaluates to false, the macros pass a string to an `NSAssertionHandler` object describing the failure. Each thread has its own `NSAssertionHandler` object. When invoked, an assertion handler prints an error message that includes the method and class (or function) containing the assertion and raises an `NSInternalInconsistencyException`.

You create assertions only using the assertion macros—you rarely need to invoke `NSAssertionHandler` methods directly. The macros for use inside methods and functions send [`handleFailureInMethod:object:file:lineNumber:description:`](nsassertionhandler/handlefailureinmethod_object_file_linenumber_description_~35b21c.md) and [`handleFailureInFunction:file:lineNumber:description:`](nsassertionhandler/handlefailureinfunction_file_linenumber_description_~2a8dde.md) messages respectively to the current assertion handler. The assertion handler for the current thread is obtained using the [`current`](nsassertionhandler/current.md) class method. See doc:nsassertionhandlerkey if you need to customize the behavior of [`NSAssertionHandler`](nsassertionhandler.md).

## Topics

### Handling Assertion Failures

- [`current`](nsassertionhandler/current.md) — Returns the `NSAssertionHandler` object associated with the current thread.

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
