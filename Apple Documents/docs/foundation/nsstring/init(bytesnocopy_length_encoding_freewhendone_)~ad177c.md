---
title: "init(bytesNoCopy:length:encoding:freeWhenDone:)"
path: /documentation/foundation/nsstring/init(bytesnocopy:length:encoding:freewhendone:)
url: https://developer.apple.com/documentation/foundation/nsstring/init(bytesnocopy:length:encoding:freewhendone:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(bytesNoCopy:length:encoding:freeWhenDone:)

*Initializer*

Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(bytesNoCopy bytes: UnsafeMutableRawPointer, length len: Int, encoding: UInt, freeWhenDone freeBuffer: Bool)
```

## Parameters

- `bytes`: A buffer of bytes interpreted in the encoding specified by `encoding`.
- `len`: The number of bytes to use from `bytes`.
- `encoding`: The character encoding of `bytes`. For possible values, see [`NSStringEncoding`](../nsstringencoding.md).
- `freeBuffer`: If [`true`](../../swift/true.md), the receiver releases the memory with `free()` when it no longer needs the data; if [`false`](../../swift/false.md) it won’t.

## Return Value

An initialized `NSString` object containing `length` bytes from `bytes` interpreted using the encoding `encoding`. The returned object may be different from the original receiver.

## Discussion

If an error occurs during the creation of the string, then `bytes` isn’t freed even if `flag` is [`true`](../../swift/true.md). In this case, the caller is responsible for freeing the buffer. This allows the caller to continue trying to create a string with the buffer, without having the buffer deallocated.

## See Also

### Creating and Initializing Strings

- [`init()`](init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(characters:length:)`](init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(charactersNoCopy:length:freeWhenDone:)`](init(charactersnocopy_length_freewhendone_)~2f9ae7.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`localizedUserNotificationString(forKey:arguments:)`](localizedusernotificationstring(forkey_arguments_)~611a7d.md) — Returns a localized string intended for display in a notification alert.
- [`localizedStringWithFormat(_:_:)`](localizedstringwithformat(____)~6e251a.md)
- [`unichar`](../unichar.md) — Type for UTF-16 code units.
