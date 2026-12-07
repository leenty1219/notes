---
title: "NSScriptExecutionContext"
path: /documentation/foundation/nsscriptexecutioncontext
url: https://developer.apple.com/documentation/foundation/nsscriptexecutioncontext
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptExecutionContext

*Class*

The context in which the current script command is executed.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptExecutionContext
```

## Overview

An `NSScriptExecutionContext` object is a shared instance (there is only one instance of the class) that represents the context in which the current script command is executed. `NSScriptExecutionContext` tracks global state relating to the command being executed, especially the top-level container object (that is, the container implied by a specifier object that specifies no container) used in an evaluation of an [`NSScriptObjectSpecifier`](nsscriptobjectspecifier.md) object.

In most cases, the top-level container for a complete series of nested object specifiers is automatically set to the application object (`NSApp`), and you can get this object with the [`topLevelObject`](nsscriptexecutioncontext/toplevelobject.md) method. But you can also set this top-level container to something else (using [`topLevelObject`](nsscriptexecutioncontext/toplevelobject.md)) if the situation warrants it.

It is unlikely that you will need to subclass `NSScriptExecutionContext`.

## Topics

### Getting the current context

- [`shared()`](nsscriptexecutioncontext/shared().md) — Returns the shared `NSScriptExecutionContext` instance.

### Getting and setting the container object

- [`topLevelObject`](nsscriptexecutioncontext/toplevelobject.md) — Sets the top-level object for an object-specifier evaluation.
- [`objectBeingTested`](nsscriptexecutioncontext/objectbeingtested.md) — Sets the top-level container object currently being tested in a “whose” qualifier to a given object.
- [`rangeContainerObject`](nsscriptexecutioncontext/rangecontainerobject.md) — Sets the top-level container object for a range-specifier evaluation to a give object.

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
- [`NSScriptCoercionHandler`](nsscriptcoercionhandler.md) — A mechanism for converting one kind of scripting data to another.
