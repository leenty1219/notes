---
title: "SFSafariSettings"
path: /documentation/safariservices/sfsafarisettings
url: https://developer.apple.com/documentation/safariservices/sfsafarisettings
kind: class
module: Safari Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 26.0+"
---

# SFSafariSettings

*Class*

A class that provides your app access to several of Safari’s settings options.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 26.0+

```swift
class SFSafariSettings
```

## Mentioned in

- [Importing data exported from Safari](importing-data-exported-from-safari.md)

## Overview

This class allows your app to present Safari’s extension settings pane or the Export Browsing Data sheet, which enables a person to export their Safari browsing data to a file.

## Topics

### Accessing Safari extensions

- [`openExtensionsSettings(forIdentifiers:completionHandler:)`](sfsafarisettings/openextensionssettings(foridentifiers_completionhandler_)~b0b304.md) — Presents the extensions pane from Safari Settings.

### Exporting browsing data to a file

- [`openExportBrowsingDataSettings(completionHandler:)`](sfsafarisettings/openexportbrowsingdatasettings(completionhandler_)~ca86f8.md) — Presents the Export Browsing Data sheet from Safari Settings.

### Type Methods

- [`checkAutoFillUserNamesAndPasswordsEnabled(completionHandler:)`](sfsafarisettings/checkautofillusernamesandpasswordsenabled(completionhandler_)~05c621.md) — Query the value of the Safari settings toggle for AutoFill > User names and passwords

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Safari content in your app

- [Importing data exported from Safari](importing-data-exported-from-safari.md) — Transfer bookmarks, saved passwords, and other information between browsers.
- [`SFSafariViewController`](sfsafariviewcontroller.md) — An object that provides a visible standard interface for browsing the web.
- [`SFAuthenticationSession.CompletionHandler`](sfauthenticationsession/completionhandler.md) — The completion handler for an authentication session when the user cancels or finishes the login.
