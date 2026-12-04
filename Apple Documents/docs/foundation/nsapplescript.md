---
title: "NSAppleScript"
path: /documentation/foundation/nsapplescript
url: https://developer.apple.com/documentation/foundation/nsapplescript
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAppleScript

*Class*

An object that provides the ability to load, compile, and execute scripts.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSAppleScript
```

## Overview

This class provides applications with the ability to

- load a script from a URL or from a text string
- compile or execute a script or an individual Apple event
- obtain an `NSAppleEventDescriptor` containing the reply from an executed script or event
- obtain an attributed string for a compiled script, suitable for display in a script editor
- obtain various kinds of information about any errors that may occur

> **Important**
>
>  `NSAppleScript` provides the [`executeAppleEvent(_:error:)`](nsapplescript/executeappleevent(__error_)~f73f8d.md) method so that you can send an Apple event to invoke a handler in a script. (In an AppleScript script, a handler is the equivalent of a function.) However, you cannot use this method to send Apple events to other applications.

When you create an instance of `NSAppleScript` object, you can use a URL to specify a script that can be in either text or compiled form, or you can supply the script as a string. Should an error occur when compiling or executing the script, several of the methods return a dictionary containing error information. The keys for obtaining error information, such as [`errorMessage`](nsapplescript/errormessage.md), are described in the Constants section.

See also NSAppleScript Additions Reference in the Application Kit framework, which defines a method that returns the syntax-highlighted source code for a script.

## Topics

### Initializing a Script

- [`init(contentsOf:error:)`](nsapplescript/init(contentsof_error_)~0232a1.md) — Initializes a newly allocated script instance from the source identified by the passed URL.
- [`init(source:)`](nsapplescript/init(source_)~329c93.md) — Initializes a newly allocated script instance from the passed source.

### Getting Information About a Script

- [`isCompiled`](nsapplescript/iscompiled.md) — A Boolean value that indicates whether the receiver’s script has been compiled.
- [`source`](nsapplescript/source.md) — The script source for the receiver.

### Compiling and Executing a Script

- [`compileAndReturnError(_:)`](nsapplescript/compileandreturnerror(__)~389d56.md) — Compiles the receiver, if it is not already compiled.
- [`executeAndReturnError(_:)`](nsapplescript/executeandreturnerror(__)~a8e90e.md) — Executes the receiver, compiling it first if it is not already compiled.
- [`executeAppleEvent(_:error:)`](nsapplescript/executeappleevent(__error_)~f73f8d.md) — Executes an Apple event in the context of the receiver, as a means of allowing the application to invoke a handler in the script.

### Constants

- [Error Dictionary Keys](error-dictionary-keys.md) — If the result of [`init(contentsOf:error:)`](nsapplescript/init(contentsof_error_)~0232a1.md), [`compileAndReturnError(_:)`](nsapplescript/compileandreturnerror(__)~389d56.md), [`executeAndReturnError(_:)`](nsapplescript/executeandreturn...

### Instance Properties

- [`richTextSource`](nsapplescript/richtextsource.md) — Returns the syntax-highlighted source code of the receiver if the receiver has been compiled and its source code is available.

### Initializers

- [`init(contentsOfURL:error:)`](nsapplescript/init(contentsofurl_error_)~1c1f44.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
