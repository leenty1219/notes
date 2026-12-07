---
title: "getObjectValue(_:for:range:)"
path: /documentation/foundation/dateformatter/getobjectvalue(_:for:range:)
url: https://developer.apple.com/documentation/foundation/dateformatter/getobjectvalue(_:for:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getObjectValue(_:for:range:)

*Instance Method*

Returns by reference a date representation of a specified string and its date range, as well as a Boolean value that indicates whether the system can parse the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getObjectValue(_ obj: AutoreleasingUnsafeMutablePointer<AnyObject?>?, for string: String, range rangep: UnsafeMutablePointer<NSRange>?) throws
```

## Parameters

- `obj`: If the receiver is able to parse `string`, upon return contains a date representation of `string`.
- `string`: The string to parse.
- `rangep`: If the receiver is able to parse `string`, upon return contains the range of `string` used to create the date.

## Discussion

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`string(for:)`](../formatter/string(for_)~5fe107.md) — The default implementation of this method raises an exception.

### Converting Objects

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representation of a specified string that the system interprets using the receiver’s current settings.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string representation of a specified date that the system formats using the receiver’s current settings.
- [`localizedString(from:dateStyle:timeStyle:)`](localizedstring(from_datestyle_timestyle_)~1334e3.md) — Returns a string representation of a specified date, that the system formats for the current locale using the specified date and time styles.
