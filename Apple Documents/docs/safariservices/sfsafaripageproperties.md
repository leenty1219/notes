---
title: "SFSafariPageProperties"
path: /documentation/safariservices/sfsafaripageproperties
url: https://developer.apple.com/documentation/safariservices/sfsafaripageproperties
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariPageProperties

*Class*

An object that captures information about a webpage.

**Availability:** macOS 10.12+

```swift
class SFSafariPageProperties
```

## Mentioned in

- [Adjusting website access permissions](adjusting-website-access-permissions.md)

## Overview

Use the properties object to retrieve page information, such as the current URL, page title, active status, and private browsing status.

## Topics

### Getting the Safari Page Properties

- [`isActive`](sfsafaripageproperties/isactive.md) — A Boolean value that indicates whether the page is currently active.
- [`title`](sfsafaripageproperties/title.md) — The title of the page.
- [`url`](sfsafaripageproperties/url.md) — Indicates the URL of the page.
- [`usesPrivateBrowsing`](sfsafaripageproperties/usesprivatebrowsing.md) — A Boolean value that indicates whether the page is using Safari Private Browsing.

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

### Injected style sheets and scripts

- [Using injected style sheets and scripts](using-injected-style-sheets-and-scripts.md) — Learn how you can affect the appearance or behavior of a webpage by using injected style sheets and scripts.
- [Injecting a script into a webpage](injecting-a-script-into-a-webpage.md) — Inject a script that you write for a Safari app extension into a webpage.
- [Injecting CSS style sheets into a webpage](injecting-css-style-sheets-into-a-webpage.md) — Add to or override styles by injecting CSS style sheets into webpages.
- [Passing messages between Safari app extensions and injected scripts](passing-messages-between-safari-app-extensions-and-injected-scripts.md) — Communicate between your Safari app extension and injected scripts.
- [`SFSafariExtensionHandler`](sfsafariextensionhandler.md) — A base class that you subclass to handle events in your Safari app extension.
- [`SFSafariExtensionManager`](sfsafariextensionmanager.md) — A class that your app uses to find out the current state of a Safari extension.
- [`SFSafariExtensionState`](sfsafariextensionstate.md) — The state of a Safari extension.
- [`SFSafariExtensionHandling`](sfsafariextensionhandling.md) — A protocol for implementing event handling in a Safari app extension.
- [`SFExtensionProfileKey`](sfextensionprofilekey.md) — A string the system uses as a key in a user info dictionary to identify a profile identifier.
