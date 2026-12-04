---
title: "localizedUserNotificationString(forKey:arguments:)"
path: /documentation/foundation/nsstring/localizedusernotificationstring(forkey:arguments:)
url: https://developer.apple.com/documentation/foundation/nsstring/localizedusernotificationstring(forkey:arguments:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, visionOS 1.0+, watchOS 3.0+"
---

# localizedUserNotificationString(forKey:arguments:)

*Type Method*

Returns a localized string intended for display in a notification alert.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.14+, visionOS 1.0+, watchOS 3.0+

```swift
class func localizedUserNotificationString(forKey key: String, arguments: [Any]?) -> String
```

## Parameters

- `key`: The key to use when looking up the string in the app’s `Localizable.strings` file.
- `arguments`: An array of values to substitute for escaped characters in the string.

## Return Value

A string whose value is created dynamically from a localized string resource. If a string resource corresponding to the specified `key` cannot be found, this method returns `key`.

## Discussion

When configuring the content of a local notification using the User Notifications framework, use this method to create strings whose contents are stored in your app’s `Localizable.strings` file. When the notification is about to be displayed, the string object uses the key and arguments you specify to load the appropriate localized version of the string. If the localized string has any escaped character sequences—that is, special characters proceeded by a percent (%) sign—those character sequences are replaced by the values in the `arguments` parameter.

For information about how strings are formatted, see [String Resources](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/LoadingResources/Strings/Strings.html#//apple_ref/doc/uid/10000051i-CH6) in [Resource Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/LoadingResources/Introduction/Introduction.html#//apple_ref/doc/uid/10000051i).

## See Also

### Creating and Initializing Strings

- [`init()`](init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(bytesNoCopy:length:encoding:freeWhenDone:)`](init(bytesnocopy_length_encoding_freewhendone_)~ad177c.md) — Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.
- [`init(characters:length:)`](init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(charactersNoCopy:length:freeWhenDone:)`](init(charactersnocopy_length_freewhendone_)~2f9ae7.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(format:arguments:)`](init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`init(format:locale:arguments:)`](init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`localizedStringWithFormat(_:_:)`](localizedstringwithformat(____)~6e251a.md)
- [`unichar`](../unichar.md) — Type for UTF-16 code units.
