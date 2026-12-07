---
title: "ListFormatter"
path: /documentation/foundation/listformatter
url: https://developer.apple.com/documentation/foundation/listformatter
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ListFormatter

*Class*

An object that provides locale-correct formatting of a list of items using the appropriate separator and conjunction.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ListFormatter
```

## Overview

The list formatter isn’t aware of the context where the formatted string will be used and doesn’t provide capitalization customization of the list items. The formatted result may not be grammatically correct if placed in a sentence, and it should only be used in a standalone manner.

## Topics

### Converting Arrays to Formatted Lists

- [`string(from:)`](listformatter/string(from_)~d8553b.md) — Creates a formatted string for an array of items.
- [`string(for:)`](listformatter/string(for_)~5fe107.md) — Creates a formatted string for an array of items.
- [`localizedString(byJoining:)`](listformatter/localizedstring(byjoining_)~a21be3.md) — Constructs a formatted string from an array of strings that uses the list format specific to the current locale.

### Configuring Formatter Options

- [`itemFormatter`](listformatter/itemformatter.md) — An object that formats each item in the list.
- [`locale`](listformatter/locale.md) — The locale to use when formatting items in the list.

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
