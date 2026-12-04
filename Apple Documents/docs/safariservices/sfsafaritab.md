---
title: "SFSafariTab"
path: /documentation/safariservices/sfsafaritab
url: https://developer.apple.com/documentation/safariservices/sfsafaritab
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariTab

*Class*

A proxy for a tab in a Safari window.

**Availability:** macOS 10.12+

```swift
class SFSafariTab
```

## Topics

### Accessing Pages

- [`getActivePage(completionHandler:)`](sfsafaritab/getactivepage(completionhandler_)~f897c1.md) — Calls the completion handler passing the active page in the tab.
- [`getPagesWithCompletionHandler(_:)`](sfsafaritab/getpageswithcompletionhandler(__)~26a78c.md) — Calls the completion handler with all of the tab’s active and preloading pages.

### Activating Tabs

- [`activate(completionHandler:)`](sfsafaritab/activate(completionhandler_)~2bb38c.md) — Activates the tab.

### Instance Methods

- [`close()`](sfsafaritab/close().md)
- [`getContainingWindow(completionHandler:)`](sfsafaritab/getcontainingwindow(completionhandler_)~b73cf6.md)
- [`navigate(to:)`](sfsafaritab/navigate(to_)~2b4909.md)

### Initializers

- [`init(coder:)`](sfsafaritab/init(coder_)~4dd5ba.md)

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
- [`SFSafariPage`](sfsafaripage.md) — A proxy for a Safari webpage.
