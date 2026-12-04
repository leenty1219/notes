---
title: "SFSafariApplication"
path: /documentation/safariservices/sfsafariapplication
url: https://developer.apple.com/documentation/safariservices/sfsafariapplication
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariApplication

*Class*

A proxy for the Safari app.

**Availability:** macOS 10.12+

```swift
class SFSafariApplication
```

## Overview

The `SFSafariApplication` class is used by a Safari app extension to access the active Safari window, open a new window, and update the toolbar items on a window. An application that acts as a host container for a Safari app extension can use this class to send messages to the app extension. There is no object instance for this class.

## Topics

### Communicating With the App Extension

- [`dispatchMessage(withName:toExtensionWithIdentifier:userInfo:completionHandler:)`](sfsafariapplication/dispatchmessage(withname_toextensionwithidentifier_userinfo_completionhandler_)~287591.md) — Sends a message to a Safari app extension, launching Safari if necessary.

### Working with Windows

- [`getActiveWindow(completionHandler:)`](sfsafariapplication/getactivewindow(completionhandler_)~d2f1e8.md) — Calls the completion handler with the active browser window.
- [`openWindow(with:completionHandler:)`](sfsafariapplication/openwindow(with_completionhandler_)~7d4165.md) — Opens a new window with the desired webpage.
- [`showPreferencesForExtension(withIdentifier:completionHandler:)`](sfsafariapplication/showpreferencesforextension(withidentifier_completionhandler_)~8576d7.md) — Launches Safari and opens the preferences panel for a Safari app extension.

### Updating Toolbar Items

- [`setToolbarItemsNeedUpdate()`](sfsafariapplication/settoolbaritemsneedupdate().md) — Updates the enabled states and badges of toolbar items.

### Type Methods

- [`getAllWindows(completionHandler:)`](sfsafariapplication/getallwindows(completionhandler_)~9e418a.md)
- [`getHostApplication(completionHandler:)`](sfsafariapplication/gethostapplication(completionhandler_)~4cae4b.md)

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

## See Also

### Safari app extensions

- [Safari app extensions](safari-app-extensions.md) — Learn how Safari app extensions extend the web-browsing experience in Safari by leveraging web technologies and native code.
- [`SFSafariExtension`](sfsafariextension.md) — A proxy for the Safari extension.
- [`SFSafariWindow`](sfsafariwindow.md) — A proxy for a Safari window.
- [`SFSafariPage`](sfsafaripage.md) — A proxy for a Safari webpage.
- [`SFSafariTab`](sfsafaritab.md) — A proxy for a tab in a Safari window.
