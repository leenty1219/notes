---
title: "SFExtensionProfileKey"
path: /documentation/safariservices/sfextensionprofilekey
url: https://developer.apple.com/documentation/safariservices/sfextensionprofilekey
kind: var
module: Safari Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.1+, macOS 14.0+, visionOS 1.0+"
---

# SFExtensionProfileKey

*Global Variable*

A string the system uses as a key in a user info dictionary to identify a profile identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.1+, macOS 14.0+, visionOS 1.0+

```swift
let SFExtensionProfileKey: String
```

## Mentioned in

- [Messaging between the app and JavaScript in a Safari web extension](messaging-between-the-app-and-javascript-in-a-safari-web-extension.md)
- [Passing messages between Safari app extensions and injected scripts](passing-messages-between-safari-app-extensions-and-injected-scripts.md)

## See Also

### Injected style sheets and scripts

- [Using injected style sheets and scripts](using-injected-style-sheets-and-scripts.md) — Learn how you can affect the appearance or behavior of a webpage by using injected style sheets and scripts.
- [Injecting a script into a webpage](injecting-a-script-into-a-webpage.md) — Inject a script that you write for a Safari app extension into a webpage.
- [Injecting CSS style sheets into a webpage](injecting-css-style-sheets-into-a-webpage.md) — Add to or override styles by injecting CSS style sheets into webpages.
- [Passing messages between Safari app extensions and injected scripts](passing-messages-between-safari-app-extensions-and-injected-scripts.md) — Communicate between your Safari app extension and injected scripts.
- [`SFSafariExtensionHandler`](sfsafariextensionhandler.md) — A base class that you subclass to handle events in your Safari app extension.
- [`SFSafariExtensionManager`](sfsafariextensionmanager.md) — A class that your app uses to find out the current state of a Safari extension.
- [`SFSafariExtensionState`](sfsafariextensionstate.md) — The state of a Safari extension.
- [`SFSafariPageProperties`](sfsafaripageproperties.md) — An object that captures information about a webpage.
- [`SFSafariExtensionHandling`](sfsafariextensionhandling.md) — A protocol for implementing event handling in a Safari app extension.
