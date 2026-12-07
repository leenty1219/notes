---
title: "SFSafariExtensionHandler"
path: /documentation/safariservices/sfsafariextensionhandler
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandler
kind: class
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariExtensionHandler

*Class*

A base class that you subclass to handle events in your Safari app extension.

**Availability:** macOS 10.12+

```swift
class SFSafariExtensionHandler
```

## Mentioned in

- [Adjusting settings for contextual menu items](adjusting-settings-for-contextual-menu-items.md)
- [Building a Safari app extension](building-a-safari-app-extension.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSExtensionRequestHandling`](../foundation/nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`SFSafariExtensionHandling`](sfsafariextensionhandling.md) — A protocol for implementing event handling in a Safari app extension.

## See Also

### Injected style sheets and scripts

- [Using injected style sheets and scripts](using-injected-style-sheets-and-scripts.md) — Learn how you can affect the appearance or behavior of a webpage by using injected style sheets and scripts.
- [Injecting a script into a webpage](injecting-a-script-into-a-webpage.md) — Inject a script that you write for a Safari app extension into a webpage.
- [Injecting CSS style sheets into a webpage](injecting-css-style-sheets-into-a-webpage.md) — Add to or override styles by injecting CSS style sheets into webpages.
- [Passing messages between Safari app extensions and injected scripts](passing-messages-between-safari-app-extensions-and-injected-scripts.md) — Communicate between your Safari app extension and injected scripts.
- [`SFSafariExtensionManager`](sfsafariextensionmanager.md) — A class that your app uses to find out the current state of a Safari extension.
- [`SFSafariExtensionState`](sfsafariextensionstate.md) — The state of a Safari extension.
- [`SFSafariPageProperties`](sfsafaripageproperties.md) — An object that captures information about a webpage.
- [`SFSafariExtensionHandling`](sfsafariextensionhandling.md) — A protocol for implementing event handling in a Safari app extension.
- [`SFExtensionProfileKey`](sfextensionprofilekey.md) — A string the system uses as a key in a user info dictionary to identify a profile identifier.
