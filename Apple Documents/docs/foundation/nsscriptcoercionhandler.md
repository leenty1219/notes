---
title: "NSScriptCoercionHandler"
path: /documentation/foundation/nsscriptcoercionhandler
url: https://developer.apple.com/documentation/foundation/nsscriptcoercionhandler
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptCoercionHandler

*Class*

A mechanism for converting one kind of scripting data to another.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptCoercionHandler
```

## Overview

A shared instance of this class coerces (converts) object values to objects of another class using information supplied by classes that register with it. Coercions frequently are required during key-value coding.

## Topics

### Accessing the application’s handler

- [`shared()`](nsscriptcoercionhandler/shared().md) — Returns the shared `NSScriptCoercionHandler` for the application.

### Working with handlers

- [`coerceValue(_:to:)`](nsscriptcoercionhandler/coercevalue(__to_)~4da123.md) — Returns an object of a given class representing a given value.
- [`registerCoercer(_:selector:toConvertFrom:to:)`](nsscriptcoercionhandler/registercoercer(__selector_toconvertfrom_to_)~f288a2.md) — Registers a given object (typically a class) to handle coercions (conversions) from one given class to another.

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

### NSObject Script Support

- [NSComparisonMethods](nscomparisonmethods.md) — A collection of default comparison methods useful for performing specifier tests.
- [NSScriptingComparisonMethods](../objectivec/nsscriptingcomparisonmethods.md) — A collection of methods useful for comparing script objects.
- [NSScriptKeyValueCoding](../objectivec/nsscriptkeyvaluecoding.md) — A collection of methods that provide additional capabilities for working with key-value coding.
- [NSScriptObjectSpecifiers](nsscriptobjectspecifiers.md) — A collection of methods providing additional object specifier functionality.
- [`NSScriptExecutionContext`](nsscriptexecutioncontext.md) — The context in which the current script command is executed.
