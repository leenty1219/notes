---
title: "NSLogicalTest"
path: /documentation/foundation/nslogicaltest
url: https://developer.apple.com/documentation/foundation/nslogicaltest
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSLogicalTest

*Class*

The logical combination of one or more specifier tests.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSLogicalTest
```

## Overview

Instances of this class perform logical operations of `AND`, `OR`, and `NOT` on Boolean expressions represented by [`NSSpecifierTest`](nsspecifiertest.md) objects. These operators are equivalent to “`&&`”, “`||`”, and “`!`” in the C language.

For `AND` and `OR` operations, an `NSLogicalTest` object is typically initialized with an array containing two or more [`NSSpecifierTest`](nsspecifiertest.md) objects. [`isTrue()`](nsscriptwhosetest/istrue().md)—inherited from [`NSScriptWhoseTest`](nsscriptwhosetest.md)—evaluates the array in a manner appropriate to the logical operation. For `NOT` operations, an `NSLogicalTest` object is initialized with only one `NSSpecifierTest` object; it simply reverses the Boolean outcome of the [`isTrue()`](nsscriptwhosetest/istrue().md) method.

You don’t normally subclass `NSLogicalTest`.

## Topics

### Initializing a logical test

- [`init(andTestWith:)`](nslogicaltest/init(andtestwith_)~d2e413.md) — Returns an `NSLogicalTest` object initialized to perform an `AND` operation with the `NSSpecifierTest` objects in a given array.
- [`init(notTestWith:)`](nslogicaltest/init(nottestwith_)~c54128.md) — Returns an `NSLogicalTest` object initialized to perform a `NOT` operation on the given `NSScriptWhoseTest` object.
- [`init(orTestWith:)`](nslogicaltest/init(ortestwith_)~6bd194.md) — Returns an `NSLogicalTest` object initialized to perform an `OR` operation with the `NSSpecifierTest` objects in a given array.

### Initializers

- [`init(andTestWithTests:)`](nslogicaltest/init(andtestwithtests_)~2c306d.md)
- [`init(notTestWithTest:)`](nslogicaltest/init(nottestwithtest_)~e38ad4.md)
- [`init(orTestWithTests:)`](nslogicaltest/init(ortestwithtests_)~7010a0.md)

## Relationships

### Inherits From

- [`NSScriptWhoseTest`](nsscriptwhosetest.md) — An abstract class that provides the basis for testing specifiers one at a time or in groups.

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

### Object Matching Tests

- [`NSScriptWhoseTest`](nsscriptwhosetest.md) — An abstract class that provides the basis for testing specifiers one at a time or in groups.
- [`NSSpecifierTest`](nsspecifiertest.md) — A comparison between an object specifier and a test object.
