---
title: "init(charactersNoCopy:length:freeWhenDone:)"
path: /documentation/foundation/nsstring/init(charactersnocopy:length:freewhendone:)
url: https://developer.apple.com/documentation/foundation/nsstring/init(charactersnocopy:length:freewhendone:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(charactersNoCopy:length:freeWhenDone:)

*Initializer*

Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(charactersNoCopy characters: UnsafeMutablePointer<unichar>, length: Int, freeWhenDone freeBuffer: Bool)
```

## Parameters

- `characters`: A C array of UTF-16 code units.
- `length`: The number of characters to use from `characters`.
- `freeBuffer`: If [`true`](../../swift/true.md), the receiver releases the memory with `free()` when it no longer needs the data; if [`false`](../../swift/false.md) it won’t.

## Return Value

An initialized `NSString` object that contains `length` characters from `characters`. The returned object may be different from the original receiver.

## Discussion

If an error occurs during the creation of the string, then `bytes` is not freed even if `flag` is [`true`](../../swift/true.md). In this case, the caller is responsible for freeing the buffer. This allows the caller to continue trying to create a string with the buffer, without having the buffer deallocated.

## See Also

### Creating and Initializing Strings

- [`init()`](init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(bytesNoCopy:length:encoding:freeWhenDone:)`](init(bytesnocopy_length_encoding_freewhendone_)~ad177c.md) — Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.
- [`init(characters:length:)`](init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`localizedUserNotificationString(forKey:arguments:)`](localizedusernotificationstring(forkey_arguments_)~611a7d.md) — Returns a localized string intended for display in a notification alert.
- [`localizedStringWithFormat(_:_:)`](localizedstringwithformat(____)~6e251a.md)
- [`unichar`](../unichar.md) — Type for UTF-16 code units.
