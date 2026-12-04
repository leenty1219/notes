---
title: "NSExistsCommand"
path: /documentation/foundation/nsexistscommand
url: https://developer.apple.com/documentation/foundation/nsexistscommand
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSExistsCommand

*Class*

A command that determines whether a scriptable object exists.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSExistsCommand
```

## Overview

An instance of `NSExistsCommand` determines whether a specified scriptable object, such as a word, paragraph, or image, exists.

When an instance of `NSExistsCommand` is executed, it evaluates the receiver specifier for the command to determine if it specifies any objects.

`NSExistsCommand` is part of Cocoa’s built-in scripting support. Most applications don’t need to subclass `NSExistsCommand`.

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

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Script Commands

- [`NSScriptCommand`](nsscriptcommand.md) — A self-contained scripting statement.
- [`NSQuitCommand`](nsquitcommand.md) — A command that quits the specified app.
- [`NSSetCommand`](nssetcommand.md) — A command that sets one or more attributes or relationships to one or more values.
- [`NSMoveCommand`](nsmovecommand.md) — A command that moves one or more scriptable objects.
- [`NSCreateCommand`](nscreatecommand.md) — A command that creates a scriptable object.
- [`NSDeleteCommand`](nsdeletecommand.md) — A command that deletes a scriptable object.
- [`NSGetCommand`](nsgetcommand.md) — A command that retrieves a value or object from a scriptable object.
- [`NSCloneCommand`](nsclonecommand.md) — A command that clones one or more scriptable objects.
- [`NSCountCommand`](nscountcommand.md) — A command that counts the number of objects of a specified class in the specified object container.
- [`NSCloseCommand`](nsclosecommand.md) — A command that closes one or more scriptable objects.
