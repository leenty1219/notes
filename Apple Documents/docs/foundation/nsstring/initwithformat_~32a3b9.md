---
title: "initWithFormat:"
path: /documentation/foundation/nsstring/initwithformat:
url: https://developer.apple.com/documentation/foundation/nsstring/initwithformat:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initWithFormat:

*Instance Method*

Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (instancetype) initWithFormat:(NSString *) format;
```

## Parameters

- `format`: A format string. See [Formatting String Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/FormatStrings.html#//apple_ref/doc/uid/20000943) for examples of how to use this method, and [String Format Specifiers](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/formatSpecifiers.html#//apple_ref/doc/uid/TP40004265) for a list of format specifiers. This value must not be `nil`.

  > **Important**
>
>  Raises an `NSInvalidArgumentException` if `format` is `nil`.

## Return Value

An `NSString` object initialized by using `format` as a template into which the remaining argument values are substituted according to the system locale. The returned object may be different from the original receiver.

## Discussion

Pass a comma-separated list of variadic arguments to substitute into `format`.

This method invokes [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) without applying any localization. This is useful, for example, when working with fixed-format representations of information that is written out and read back in at a later time.

> **Important**
>
>  When working with text that’s presented to the user, use the [`localizedStringWithFormat:`](localizedstringwithformat_~9e8749.md) method, or the [`initWithFormat:locale:`](initwithformat_locale_~12f24e.md) or [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) method, passing [`current`](../nslocale/current.md) as the locale.

## See Also

### Creating and Initializing Strings

- [`string`](string.md) — Returns an empty string.
- [`init()`](init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(bytesNoCopy:length:encoding:freeWhenDone:)`](init(bytesnocopy_length_encoding_freewhendone_)~ad177c.md) — Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.
- [`init(characters:length:)`](init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(charactersNoCopy:length:freeWhenDone:)`](init(charactersnocopy_length_freewhendone_)~2f9ae7.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`initWithFormat:locale:`](initwithformat_locale_~12f24e.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale.
- [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`stringWithFormat:`](stringwithformat_~bb18ee.md) — Returns a string created by using a given format string as a template into which the remaining argument values are substituted.
- [`localizedStringWithFormat:`](localizedstringwithformat_~9e8749.md) — Returns a string created by using a given format string as a template into which the remaining argument values are substituted according to the current locale.
- [`localizedUserNotificationString(forKey:arguments:)`](localizedusernotificationstring(forkey_arguments_)~611a7d.md) — Returns a localized string intended for display in a notification alert.
- [`stringWithCharacters:length:`](stringwithcharacters_length_~fad6fd.md) — Returns a string containing a given number of characters taken from a given C array of UTF-16 code units.
