---
title: "localizedStringWithFormat:"
path: /documentation/foundation/nsstring/localizedstringwithformat:
url: https://developer.apple.com/documentation/foundation/nsstring/localizedstringwithformat:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedStringWithFormat:

*Type Method*

Returns a string created by using a given format string as a template into which the remaining argument values are substituted according to the current locale.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) localizedStringWithFormat:(NSString *) format;
```

## Parameters

- `format`: A format string. See [Formatting String Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/FormatStrings.html#//apple_ref/doc/uid/20000943) for examples of how to use this method, and [String Format Specifiers](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/formatSpecifiers.html#//apple_ref/doc/uid/TP40004265) for a list of format specifiers. This value must not be `nil`.

  Raises an `NSInvalidArgumentException` if `format` is `nil`.

## Return Value

A string created by using `format` as a template into which the following argument values are substituted according to the formatting information in the current locale.

## Discussion

Pass a comma-separated list of variadic arguments to substitute into `format`.

This method is equivalent to using [`initWithFormat:locale:`](initwithformat_locale_~12f24e.md) and passing the current locale as the locale argument.

As an example of formatting, this method replaces the decimal according to the locale in `%f` and `%d` substitutions, and calls [`description(withLocale:)`](../nsnumber/description(withlocale_)~61f96a.md) instead of [`description()`](../../objectivec/nsobject-swift.class/description().md) where necessary.

This code excerpt creates a string from another string and a float:

```objc
NSString *myString = [NSString localizedStringWithFormat:@"%@:  %f\n", @"Cost", 1234.56];
```

The resulting string has the value “`Cost: 1234.560000\n`” if the locale is `en_US`, and “`Cost: 1234,560000\n`” if the locale is `fr_FR`.

See [Formatting String Objects](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/FormatStrings.html#//apple_ref/doc/uid/20000943) for more information.

## See Also

### Creating and Initializing Strings

- [`string`](string.md) — Returns an empty string.
- [`init()`](init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(bytesNoCopy:length:encoding:freeWhenDone:)`](init(bytesnocopy_length_encoding_freewhendone_)~ad177c.md) — Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.
- [`init(characters:length:)`](init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(charactersNoCopy:length:freeWhenDone:)`](init(charactersnocopy_length_freewhendone_)~2f9ae7.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`initWithFormat:`](initwithformat_~32a3b9.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`initWithFormat:locale:`](initwithformat_locale_~12f24e.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale.
- [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`stringWithFormat:`](stringwithformat_~bb18ee.md) — Returns a string created by using a given format string as a template into which the remaining argument values are substituted.
- [`localizedUserNotificationString(forKey:arguments:)`](localizedusernotificationstring(forkey_arguments_)~611a7d.md) — Returns a localized string intended for display in a notification alert.
- [`stringWithCharacters:length:`](stringwithcharacters_length_~fad6fd.md) — Returns a string containing a given number of characters taken from a given C array of UTF-16 code units.
