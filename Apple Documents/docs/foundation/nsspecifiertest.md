---
title: "NSSpecifierTest"
path: /documentation/foundation/nsspecifiertest
url: https://developer.apple.com/documentation/foundation/nsspecifiertest
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSpecifierTest

*Class*

A comparison between an object specifier and a test object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSSpecifierTest
```

## Overview

Instances of this class represent a Boolean expression; they evaluate an object specifier and compare the resulting object to another object using a given comparison method. For more information on `NSSpecifierTest`, see the method description for its sole public method, its initializer, [`init(objectSpecifier:comparisonOperator:test:)`](nsspecifiertest/init(objectspecifier_comparisonoperator_test_)~a73205.md).

When an `NSSpecifierTest` object is properly initialized, it holds two objects:

- A “value” or “test” object used as the basis of the comparison; this object can be a regular object or object specifier (such as “blue” in “words whose color is blue”).
- An object specifier evaluating to the container (“words”).

The instance also encapsulates a selector identifying the method performing this comparison. The informal protocol [NSComparisonMethods](nscomparisonmethods.md) defines a set of comparison methods useful for this purpose, while [NSScriptingComparisonMethods](../objectivec/nsscriptingcomparisonmethods.md) describes additional methods you may need to use for scripting.

The test object is compared, using the selector, against each object in the container. Specifiers in these tests usually have [`containerIsObjectBeingTested`](nsscriptobjectspecifier/containerisobjectbeingtested.md) invoked on their topmost container.

You should rarely need to subclass `NSSpecifierTest`.

## Topics

### Initializing a specifier test

- [`init(objectSpecifier:comparisonOperator:test:)`](nsspecifiertest/init(objectspecifier_comparisonoperator_test_)~a73205.md) — Returns a specifier test initialized to evaluate a test object against an object specified by an object specifier using a given comparison operation.

### Constants

- [`NSSpecifierTest.TestComparisonOperation`](nsspecifiertest/testcomparisonoperation.md) — These are passed to  [`init(objectSpecifier:comparisonOperator:test:)`](nsspecifiertest/init(objectspecifier_comparisonoperator_test_)~a73205.md) to specify the comparison operator.

### Initializers

- [`init(coder:)`](nsspecifiertest/init(coder_)~4dd5ba.md)
- [`init(objectSpecifier:comparisonOperator:testObject:)`](nsspecifiertest/init(objectspecifier_comparisonoperator_testobject_)~46d395.md)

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
- [`NSLogicalTest`](nslogicaltest.md) — The logical combination of one or more specifier tests.
