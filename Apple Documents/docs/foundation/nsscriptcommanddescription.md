---
title: "NSScriptCommandDescription"
path: /documentation/foundation/nsscriptcommanddescription
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptCommandDescription

*Class*

A script command that a macOS app supports.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptCommandDescription
```

## Overview

A scriptable application provides scriptability information that describes the commands and objects scripters can use in scripts that target the application. An application’s scripting information is collected automatically by an instance of [`NSScriptSuiteRegistry`](nsscriptsuiteregistry.md), which creates an `NSScriptCommandDescription` for each command it finds, caches these objects in memory, and installs a command handler for each command.

A script command instance stores the name, class, argument types, and return type of a command. For example, commands in AppleScript’s Core suite include `clone`, `count`, `create`, `delete`, `exists`, and `move`.

The public methods of `NSScriptCommandDescription` are used primarily by Cocoa’s built-in scripting support in responding to Apple events that target the application. Although you can subclass the `NSScriptCommandDescription` class, it is unlikely that you would need to do so, or to create instances of it.

## Topics

### Initializing a Script Command Description

- [`init(suiteName:commandName:dictionary:)`](nsscriptcommanddescription/init(suitename_commandname_dictionary_)~e1cf14.md) — Initializes and returns a newly allocated instance of `NSScriptCommandDescription`.

### Getting Basic Information About the Command

- [`appleEventClassCode`](nsscriptcommanddescription/appleeventclasscode.md) — Returns the four-character code for the Apple event class of the receiver’s command.
- [`appleEventCode`](nsscriptcommanddescription/appleeventcode.md) — Returns the four-character code for the Apple event ID of the receiver’s command.
- [`commandClassName`](nsscriptcommanddescription/commandclassname.md) — Returns the name of the class that will be instantiated to handle the command.
- [`commandName`](nsscriptcommanddescription/commandname.md) — Returns the name of the command.
- [`suiteName`](nsscriptcommanddescription/suitename.md) — Returns the name of the suite that contains the command described by the receiver.

### Getting Command Argument Information

- [`appleEventCodeForArgument(withName:)`](nsscriptcommanddescription/appleeventcodeforargument(withname_)~cddff3.md) — Returns the Apple event code for the specified command argument of the receiver.
- [`argumentNames`](nsscriptcommanddescription/argumentnames.md) — Returns the names (or keys) for all arguments of the receiver’s command.
- [`isOptionalArgument(withName:)`](nsscriptcommanddescription/isoptionalargument(withname_)~05c585.md) — Returns a Boolean value that indicates whether the command argument identified by the specified argument key is an optional argument.
- [`typeForArgument(withName:)`](nsscriptcommanddescription/typeforargument(withname_)~5767a1.md) — Returns the type of the command argument identified by the specified key.

### Getting Command Return-Type Information

- [`appleEventCodeForReturnType`](nsscriptcommanddescription/appleeventcodeforreturntype.md) — Returns the Apple event code that identifies the command’s return type.
- [`returnType`](nsscriptcommanddescription/returntype.md) — Returns the return type of the command.

### Creating Commands

- [`createCommandInstance()`](nsscriptcommanddescription/createcommandinstance().md) — Creates and returns an instance of the command object described by the receiver.
- [`createCommandInstance(with:)`](nsscriptcommanddescription/createcommandinstance(with_)~1df1bd.md) — Creates and returns an instance of the command object described by the receiver in the specified memory zone.

### Initializers

- [`init(coder:)`](nsscriptcommanddescription/init(coder_)~4dd5ba.md)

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Script Dictionary Description

- [`NSScriptSuiteRegistry`](nsscriptsuiteregistry.md) — The top-level repository of scriptability information for an app at runtime.
- [`NSScriptClassDescription`](nsscriptclassdescription.md) — A scriptable class that a macOS app supports.
- [`NSClassDescription`](nsclassdescription.md) — An abstract class that provides the interface for querying the relationships and properties of a class.
