---
title: "Formatter"
path: /documentation/foundation/formatter
url: https://developer.apple.com/documentation/foundation/formatter
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Formatter

*Class*

An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Formatter
```

## Overview

The Foundation framework provides several concrete subclasses of [`Formatter`](formatter.md), including [`ByteCountFormatter`](bytecountformatter.md), [`DateFormatter`](dateformatter.md), [`DateComponentsFormatter`](datecomponentsformatter.md), [`DateIntervalFormatter`](dateintervalformatter.md), [`MeasurementFormatter`](measurementformatter.md), [`NumberFormatter`](numberformatter.md), and [`PersonNameComponentsFormatter`](personnamecomponentsformatter.md).

> **Tip**
>
>  In Swift, you can use implementations of [`FormatStyle`](formatstyle.md) rather than [`Formatter`](formatter.md). The [`FormatStyle`](formatstyle.md) API offers a declarative idiom for customizing the formatting of various types. Also, Foundation caches identical [`FormatStyle`](formatstyle.md) instances, so you don’t need to pass them around your app, or risk wasting memory with duplicate formatters.

### Subclassing Notes

[`Formatter`](formatter.md) is intended for subclassing. A custom formatter can restrict the input and enhance the display of data in novel ways. For example, you could have a custom formatter that ensures that serial numbers entered by a user conform to predefined formats. Before you decide to create a custom formatter, make sure that you cannot configure the public subclasses to satisfy your requirements.

For instructions on how to create your own custom formatter, see [Creating a Custom Formatter](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/Articles/CreatingACustomFormatter.html#//apple_ref/doc/uid/20000196).

## Topics

### Creating Formatters

- [Displaying Human-Friendly Content](displaying-human-friendly-content.md) — Convert data into readable strings or Swift objects using formatters.

### Getting Textual Representations of Object Values

- [`string(for:)`](formatter/string(for_)~5fe107.md) — The default implementation of this method raises an exception.
- [`attributedString(for:withDefaultAttributes:)`](formatter/attributedstring(for_withdefaultattributes_)~008b64.md) — The default implementation returns `nil` to indicate that the formatter object does not provide an attributed string.
- [`editingString(for:)`](formatter/editingstring(for_)~6436a3.md) — The default implementation of this method invokes [`string(for:)`](formatter/string(for_)~5fe107.md).

### Getting Object Values for Textual Representations

- [`getObjectValue(_:for:errorDescription:)`](formatter/getobjectvalue(__for_errordescription_)~e58dd2.md) — The default implementation of this method raises an exception.

### Validating Partial Strings

- [`isPartialStringValid(_:newEditingString:errorDescription:)`](formatter/ispartialstringvalid(__neweditingstring_errordescription_)~151ed5.md) — Returns a Boolean value that indicates whether a partial string is valid.
- [`isPartialStringValid(_:proposedSelectedRange:originalString:originalSelectedRange:errorDescription:)`](formatter/ispartialstringvalid(__proposedselectedrange_originalstring_originalselectedrange_errordescription_)~ffb13e.md) — This method should be implemented in subclasses that want to validate user changes to a string in a field, where the user changes are not necessarily at the end of the string, and preserve the selection (or set a different one, such as s...

### Constants

- [`Formatter.Context`](formatter/context.md) — The formatting context for a formatter.
- [`Formatter.UnitStyle`](formatter/unitstyle.md) — Specifies the width of the unit, determining the textual representation.

### Initializers

- [`init(coder:)`](formatter/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`ByteCountFormatter`](bytecountformatter.md) — A formatter that converts a byte count value into a localized description that is formatted with the appropriate byte modifier (KB, MB, GB and so on).
- [`DateComponentsFormatter`](datecomponentsformatter.md) — A formatter that creates string representations of quantities of time.
- [`DateFormatter`](dateformatter.md) — A formatter that converts between dates and their textual representations.
- [`DateIntervalFormatter`](dateintervalformatter.md) — A formatter that creates string representations of time intervals.
- [`EnergyFormatter`](energyformatter.md) — A formatter that provides localized descriptions of energy values.
- [`ISO8601DateFormatter`](iso8601dateformatter.md) — A formatter that converts between dates and their ISO 8601 string representations.
- [`LengthFormatter`](lengthformatter.md) — A formatter that provides localized descriptions of linear distances, such as length and height measurements.
- [`ListFormatter`](listformatter.md) — An object that provides locale-correct formatting of a list of items using the appropriate separator and conjunction.
- [`MassFormatter`](massformatter.md) — A formatter that provides localized descriptions of mass and weight values.
- [`MeasurementFormatter`](measurementformatter.md) — A formatter that provides localized representations of units and measurements.
- [`NumberFormatter`](numberformatter.md) — A formatter that converts between numeric values and their textual representations.
- [`PersonNameComponentsFormatter`](personnamecomponentsformatter.md) — A formatter that provides localized representations of the components of a person’s name.
- [`RelativeDateTimeFormatter`](relativedatetimeformatter.md) — A formatter that creates locale-aware string representations of a relative date or time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
