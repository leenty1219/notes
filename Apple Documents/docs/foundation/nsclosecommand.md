---
title: "NSCloseCommand"
path: /documentation/foundation/nsclosecommand
url: https://developer.apple.com/documentation/foundation/nsclosecommand
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSCloseCommand

*Class*

A command that closes one or more scriptable objects.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSCloseCommand
```

## Overview

An instance of `NSCloseCommand` closes the specified scriptable object or objects—typically a document or window (and its associated document, if any). The command may optionally specify a location to save in and how to handle modified documents (by automatically saving changes, not saving them, or asking the user).

`NSCloseCommand` is part of Cocoa’s built-in scripting support. It works automatically to support the `close` command through key-value coding. Most applications don’t need to subclass `NSCloseCommand` or call its methods.

## Topics

### Accessing save options

- [`saveOptions`](nsclosecommand/saveoptions.md) — Returns a constant indicating how to deal with closing any modified documents.

### Constants

- [`NSSaveOptions`](nssaveoptions.md) — The [`saveOptions`](nsclosecommand/saveoptions.md) method returns one of the following constants to indicate how to deal with saving any modified documents:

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
- [`NSDeleteCommand`](nsdeletecommand.md) — A command that deletes a scriptable object.
- [`NSExistsCommand`](nsexistscommand.md) — A command that determines whether a scriptable object exists.
- [`NSGetCommand`](nsgetcommand.md) — A command that retrieves a value or object from a scriptable object.
- [`NSCloneCommand`](nsclonecommand.md) — A command that clones one or more scriptable objects.
- [`NSCountCommand`](nscountcommand.md) — A command that counts the number of objects of a specified class in the specified object container.
