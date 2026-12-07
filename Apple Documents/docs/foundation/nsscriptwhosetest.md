---
title: "NSScriptWhoseTest"
path: /documentation/foundation/nsscriptwhosetest
url: https://developer.apple.com/documentation/foundation/nsscriptwhosetest
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptWhoseTest

*Class*

An abstract class that provides the basis for testing specifiers one at a time or in groups.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptWhoseTest
```

## Overview

`NSScriptWhoseTest` is an abstract class whose sole method is [`isTrue()`](nsscriptwhosetest/istrue().md). Two concrete subclasses of `NSScriptWhoseTest` generate objects representing Boolean expressions comparing one object with another and objects representing multiple Boolean expressions connected by logical operators (`OR`, `AND`, `NOT`). These classes are, respectively, [`NSSpecifierTest`](nsspecifiertest.md) and [`NSLogicalTest`](nslogicaltest.md). In evaluating itself, an [`NSWhoseSpecifier`](nswhosespecifier.md) invokes the [`isTrue()`](nsscriptwhosetest/istrue().md) method of its “test” object.

You shouldn’t need to subclass `NSScriptWhoseTest`, and you should rarely need to subclass one of its subclasses.

## Topics

### Evaluating a test

- [`isTrue()`](nsscriptwhosetest/istrue().md) — Returns a Boolean value that indicates whether the test represented by the receiver evaluates to true.

### Initializers

- [`init()`](nsscriptwhosetest/init().md)
- [`init(coder:)`](nsscriptwhosetest/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSLogicalTest`](nslogicaltest.md) — The logical combination of one or more specifier tests.
- [`NSSpecifierTest`](nsspecifiertest.md) — A comparison between an object specifier and a test object.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Object Matching Tests

- [`NSSpecifierTest`](nsspecifiertest.md) — A comparison between an object specifier and a test object.
- [`NSLogicalTest`](nslogicaltest.md) — The logical combination of one or more specifier tests.
