---
title: "SFSafariWindow"
path: /documentation/safariservices/sfsafariwindow
url: https://developer.apple.com/documentation/safariservices/sfsafariwindow
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariWindow

*Class*

A proxy for a Safari window.

**Availability:** macOS 10.12+

```swift
class SFSafariWindow
```

## Mentioned in

- [Adjusting settings for a toolbar item](adjusting-settings-for-a-toolbar-item.md)

## Topics

### Working with Tabs

- [`getActiveTab(completionHandler:)`](sfsafariwindow/getactivetab(completionhandler_)~3d46e5.md) — Calls the completion handler with the active tab in the target window.
- [`openTab(with:makeActiveIfPossible:completionHandler:)`](sfsafariwindow/opentab(with_makeactiveifpossible_completionhandler_)~472f96.md) — Opens a tab at the end of the tab bar.

### Getting the Toolbar Item

- [`getToolbarItem(completionHandler:)`](sfsafariwindow/gettoolbaritem(completionhandler_)~57ae4a.md) — Gets the extension’s toolbar item from the target window.

### Instance Methods

- [`close()`](sfsafariwindow/close().md)
- [`getAllTabs(completionHandler:)`](sfsafariwindow/getalltabs(completionhandler_)~e2dc27.md)

### Initializers

- [`init(coder:)`](sfsafariwindow/init(coder_)~4dd5ba.md)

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
- [`SFSafariPage`](sfsafaripage.md) — A proxy for a Safari webpage.
- [`SFSafariTab`](sfsafaritab.md) — A proxy for a tab in a Safari window.
