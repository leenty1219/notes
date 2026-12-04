---
title: "ByteCountFormatter"
path: /documentation/foundation/bytecountformatter
url: https://developer.apple.com/documentation/foundation/bytecountformatter
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ByteCountFormatter

*Class*

A formatter that converts a byte count value into a localized description that is formatted with the appropriate byte modifier (KB, MB, GB and so on).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class ByteCountFormatter
```

## Overview

> **Tip**
>
>  In Swift, you can use [`ByteCountFormatStyle`](bytecountformatstyle.md) or [`Measurement.FormatStyle.ByteCount`](measurement/formatstyle/bytecount.md) rather than [`ByteCountFormatter`](bytecountformatter.md). The [`FormatStyle`](formatstyle.md) API offers a declarative idiom for customizing the formatting of various types. Also, Foundation caches identical [`FormatStyle`](formatstyle.md) instances, so you don’t need to pass them around your app, or risk wasting memory with duplicate formatters.

## Topics

### Creating Strings from Byte Count

- [`string(fromByteCount:countStyle:)`](bytecountformatter/string(frombytecount_countstyle_)~ff2219.md) — Converts a byte count into the specified string format without creating an `NSNumber` object.
- [`string(fromByteCount:)`](bytecountformatter/string(frombytecount_)~82f051.md) — Converts a byte count into a string without creating an `NSNumber` object.

### Setting Formatting Styles

- [`formattingContext`](bytecountformatter/formattingcontext.md) — Specify the formatting context for the formatted string.
- [`countStyle`](bytecountformatter/countstyle-swift.property.md) — Specify the number of bytes to be used for kilobytes.
- [`allowsNonnumericFormatting`](bytecountformatter/allowsnonnumericformatting.md) — Determines whether to allow more natural display of some values.
- [`includesActualByteCount`](bytecountformatter/includesactualbytecount.md) — Determines whether to include the number of bytes after the formatted string.
- [`isAdaptive`](bytecountformatter/isadaptive.md) — Determines the display style of the size representation.
- [`allowedUnits`](bytecountformatter/allowedunits.md) — Specify the units that can be used in the output.
- [`includesCount`](bytecountformatter/includescount.md) — Determines whether to include the count in the resulting formatted string.
- [`includesUnit`](bytecountformatter/includesunit.md) — Determines whether to include the units in the resulting formatted string.
- [`zeroPadsFractionDigits`](bytecountformatter/zeropadsfractiondigits.md) — Determines whether to zero pad fraction digits so a consistent number of characters is displayed in a representation.

### Constants

- [`ByteCountFormatter.Units`](bytecountformatter/units.md) — Specifies the units appropriate for the formatter to display. Specifying any units explicitly causes just those units to be used in showing the number.
- [`ByteCountFormatter.CountStyle`](bytecountformatter/countstyle-swift.enum.md) — Specifies display of file or storage byte counts. The display style is platform specific.

### Instance Methods

- [`string(for:)`](bytecountformatter/string(for_)~5fe107.md) — Formats `obj` as a byte count (if `obj` is an `NSNumber`) or specific byte measurement (if `obj` is an `NSMeasurement`) using the receiver’s settings.
- [`string(from:)`](bytecountformatter/string(from_)~d8553b.md) — Formats the value of the given measurement using the receiver’s `countStyle`.

### Type Methods

- [`string(from:countStyle:)`](bytecountformatter/string(from_countstyle_)~d791ad.md) — Formats the value of the given measurement using the given `countStyle`.

## Relationships

### Inherits From

- [`Formatter`](formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
