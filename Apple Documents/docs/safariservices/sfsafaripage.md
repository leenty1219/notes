---
title: "SFSafariPage"
path: /documentation/safariservices/sfsafaripage
url: https://developer.apple.com/documentation/safariservices/sfsafaripage
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariPage

*Class*

A proxy for a Safari webpage.

**Availability:** macOS 10.12+

```swift
class SFSafariPage
```

## Overview

Use an `SFSafariPage` object in your Safari app extension to send messages to injected content scripts, access page properties, and reload the page.

## Topics

### Messaging Injected Scripts

- [`dispatchMessageToScript(withName:userInfo:)`](sfsafaripage/dispatchmessagetoscript(withname_userinfo_)~f869b2.md) — Dispatches a message from the app extension to the content script injected in this page.

### Getting Page Information

- [`getPropertiesWithCompletionHandler(_:)`](sfsafaripage/getpropertieswithcompletionhandler(__)~482321.md) — Retrieves the properties of the webpage.

### Reloading the Page

- [`reload()`](sfsafaripage/reload().md) — Tells Safari to reload the webpage.

### Instance Methods

- [`getContainingTab(completionHandler:)`](sfsafaripage/getcontainingtab(completionhandler_)~f0affc.md)
- [`getScreenshotOfVisibleArea(completionHandler:)`](sfsafaripage/getscreenshotofvisiblearea(completionhandler_)~766673.md)

### Initializers

- [`init(coder:)`](sfsafaripage/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Safari app extensions

- [Safari app extensions](safari-app-extensions.md) — Learn how Safari app extensions extend the web-browsing experience in Safari by leveraging web technologies and native code.
- [`SFSafariExtension`](sfsafariextension.md) — A proxy for the Safari extension.
- [`SFSafariApplication`](sfsafariapplication.md) — A proxy for the Safari app.
- [`SFSafariWindow`](sfsafariwindow.md) — A proxy for a Safari window.
- [`SFSafariTab`](sfsafaritab.md) — A proxy for a tab in a Safari window.
