---
title: "NSDeleteCommand"
path: /documentation/foundation/nsdeletecommand
url: https://developer.apple.com/documentation/foundation/nsdeletecommand
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSDeleteCommand

*Class*

A command that deletes a scriptable object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSDeleteCommand
```

## Overview

An instance of `NSDeleteCommand` deletes the specified scriptable object or objects (such as words, paragraphs, and so on).

Suppose, for example, a user executes a script that sends the command `delete the third rectangle in the first document` to the Sketch sample application (located in `/Developer/Examples/AppKit`). Cocoa creates an `NSDeleteCommand` object to perform the operation. When the command is executed, it uses the key-value coding mechanism (by invoking `removeValueAtIndex:fromPropertyWithKey:`) to remove the specified object or objects from their container. See the description for [`removeValue(at:fromPropertyWithKey:)`](../objectivec/nsobject-swift.class/removevalue(at_frompropertywithkey_)~b56d79.md) for related information.

`NSDeleteCommand` is part of Cocoa’s built-in scripting support. Most applications don’t need to subclass `NSDeleteCommand` or call its methods.

## Topics

### Working with specifiers

- [`keySpecifier`](nsdeletecommand/keyspecifier.md) — Returns a specifier for the object or objects to be deleted.
- [`setReceiversSpecifier(_:)`](nsdeletecommand/setreceiversspecifier(__)~0f611d.md) — Sets the receiver’s object specifier.

## Relationships

### Inherits From

- [`NSScriptCommand`](nsscriptcommand.md) — A self-contained scripting statement.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Script Commands

- [`NSScriptCommand`](nsscriptcommand.md) — A self-contained scripting statement.
- [`NSQuitCommand`](nsquitcommand.md) — A command that quits the specified app.
- [`NSSetCommand`](nssetcommand.md) — A command that sets one or more attributes or relationships to one or more values.
- [`NSMoveCommand`](nsmovecommand.md) — A command that moves one or more scriptable objects.
- [`NSCreateCommand`](nscreatecommand.md) — A command that creates a scriptable object.
- [`NSExistsCommand`](nsexistscommand.md) — A command that determines whether a scriptable object exists.
- [`NSGetCommand`](nsgetcommand.md) — A command that retrieves a value or object from a scriptable object.
- [`NSCloneCommand`](nsclonecommand.md) — A command that clones one or more scriptable objects.
- [`NSCountCommand`](nscountcommand.md) — A command that counts the number of objects of a specified class in the specified object container.
- [`NSCloseCommand`](nsclosecommand.md) — A command that closes one or more scriptable objects.
