---
title: "NSSetCommand"
path: /documentation/foundation/nssetcommand
url: https://developer.apple.com/documentation/foundation/nssetcommand
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSetCommand

*Class*

A command that sets one or more attributes or relationships to one or more values.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSSetCommand
```

## Overview

An instance of `NSSetCommand` sets one or more attributes or relationships to one or more values; for example, it may set the (x, y) coordinates for a window’s position or set the name of a document.

`NSSetCommand` is part of Cocoa’s built-in scripting support. It works automatically to support the `set` command through key-value coding. Most applications don’t need to subclass `NSSetCommand` or call its methods.

`NSSetCommand` uses available scripting class descriptions to determine whether it should set a value for an attribute (or property), or set a value for all elements (to-many objects). For the latter, it invokes [`replaceValue(at:inPropertyWithKey:withValue:)`](../objectivec/nsobject-swift.class/replacevalue(at_inpropertywithkey_withvalue_)~22dc04.md); for the former, it invokes [`setValue(_:forKey:)`](../objectivec/nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) (or, if the receiver overrides [`takeValue(_:forKey:)`](../objectivec/nsobject-swift.class/takevalue(__forkey_)~2f769b.md), it invokes that method, to support backward binary compatibility.)

For information on working with `set` commands, see [Getting and Setting Properties and Elements](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_get_set/SAppsGetSet.html#//apple_ref/doc/uid/TP40002164-CH18) in [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164).

## Topics

### Working with specifiers

- [`keySpecifier`](nssetcommand/keyspecifier.md) — Returns a specifier that identifies the attribute or relationship that is to be set for the receiver of the `set` AppleScript command.
- [`setReceiversSpecifier(_:)`](nssetcommand/setreceiversspecifier(__)~0f611d.md) — Sets the receiver’s object specifier.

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
- [`NSMoveCommand`](nsmovecommand.md) — A command that moves one or more scriptable objects.
- [`NSCreateCommand`](nscreatecommand.md) — A command that creates a scriptable object.
- [`NSDeleteCommand`](nsdeletecommand.md) — A command that deletes a scriptable object.
- [`NSExistsCommand`](nsexistscommand.md) — A command that determines whether a scriptable object exists.
- [`NSGetCommand`](nsgetcommand.md) — A command that retrieves a value or object from a scriptable object.
- [`NSCloneCommand`](nsclonecommand.md) — A command that clones one or more scriptable objects.
- [`NSCountCommand`](nscountcommand.md) — A command that counts the number of objects of a specified class in the specified object container.
- [`NSCloseCommand`](nsclosecommand.md) — A command that closes one or more scriptable objects.
