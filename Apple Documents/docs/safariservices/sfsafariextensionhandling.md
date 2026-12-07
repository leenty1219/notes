---
title: "SFSafariExtensionHandling"
path: /documentation/safariservices/sfsafariextensionhandling
url: https://developer.apple.com/documentation/safariservices/sfsafariextensionhandling
kind: protocol
module: Safari Services
platforms: "macOS 10.12+"
---

# SFSafariExtensionHandling

*Protocol*

A protocol for implementing event handling in a Safari app extension.

**Availability:** macOS 10.12+

```swift
protocol SFSafariExtensionHandling : NSObjectProtocol
```

## Topics

### Receiving Messages in Your App Extension

- [`messageReceived(withName:from:userInfo:)`](sfsafariextensionhandling/messagereceived(withname_from_userinfo_)~03ddab.md) — A method the system calls when the extension receives a message from an injected script.
- [`messageReceivedFromContainingApp(withName:userInfo:)`](sfsafariextensionhandling/messagereceivedfromcontainingapp(withname_userinfo_)~ce5f94.md) — A method the system calls when the extension receives a message from the extension’s containing app.

### Responding to Context Menu Selections

- [`contextMenuItemSelected(withCommand:in:userInfo:)`](sfsafariextensionhandling/contextmenuitemselected(withcommand_in_userinfo_)~1fdca7.md) — A method the system calls when a user selects one of the app extension’s context menu items.
- [`validateContextMenuItem(withCommand:in:userInfo:validationHandler:)`](sfsafariextensionhandling/validatecontextmenuitem(withcommand_in_userinfo_validationhandler_)~0de21b.md) — Validates whether a particular contextual menu item should be displayed.

### Working with Toolbar Items

- [`toolbarItemClicked(in:)`](sfsafariextensionhandling/toolbaritemclicked(in_)~31d6c3.md) — A method the system calls when a user clicks a toolbar item associated with the app extension.
- [`validateToolbarItem(in:validationHandler:)`](sfsafariextensionhandling/validatetoolbaritem(in_validationhandler_)~87b2a0.md) — Determines if a toolbar menu item should be enabled or have badge text when browser state changes.

### Working with Popovers

- [`popoverViewController()`](sfsafariextensionhandling/popoverviewcontroller().md) — Asks the handler to provide a popover view controller for display.
- [`popoverWillShow(in:)`](sfsafariextensionhandling/popoverwillshow(in_)~79d9e2.md) — Tells the handler that the app extension’s popover is about to be opened.
- [`popoverDidClose(in:)`](sfsafariextensionhandling/popoverdidclose(in_)~87a7e7.md) — Tells the handler that the app extension’s popover was closed.

### Working with Content Blockers

- [`contentBlocker(withIdentifier:blockedResourcesWith:on:)`](sfsafariextensionhandling/contentblocker(withidentifier_blockedresourceswith_on_)~415acc.md) — Tells the handler which resources a content blocker blocked on a webpage.

### Responding to Page Navigation

- [`page(_:willNavigateTo:)`](sfsafariextensionhandling/page(__willnavigateto_)~2fcb0f.md) — A method the system calls when a webpage is about to navigate to a new URL.

### Instance Methods

- [`additionalRequestHeaders(for:completionHandler:)`](sfsafariextensionhandling/additionalrequestheaders(for_completionhandler_)~a62a82.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`SFSafariExtensionHandler`](sfsafariextensionhandler.md) — A base class that you subclass to handle events in your Safari app extension.

## See Also

### Related Documentation

- [`dispatchMessage(withName:toExtensionWithIdentifier:userInfo:completionHandler:)`](sfsafariapplication/dispatchmessage(withname_toextensionwithidentifier_userinfo_completionhandler_)~287591.md) — Sends a message to a Safari app extension, launching Safari if necessary.

### Injected style sheets and scripts

- [Using injected style sheets and scripts](using-injected-style-sheets-and-scripts.md) — Learn how you can affect the appearance or behavior of a webpage by using injected style sheets and scripts.
- [Injecting a script into a webpage](injecting-a-script-into-a-webpage.md) — Inject a script that you write for a Safari app extension into a webpage.
- [Injecting CSS style sheets into a webpage](injecting-css-style-sheets-into-a-webpage.md) — Add to or override styles by injecting CSS style sheets into webpages.
- [Passing messages between Safari app extensions and injected scripts](passing-messages-between-safari-app-extensions-and-injected-scripts.md) — Communicate between your Safari app extension and injected scripts.
- [`SFSafariExtensionHandler`](sfsafariextensionhandler.md) — A base class that you subclass to handle events in your Safari app extension.
- [`SFSafariExtensionManager`](sfsafariextensionmanager.md) — A class that your app uses to find out the current state of a Safari extension.
- [`SFSafariExtensionState`](sfsafariextensionstate.md) — The state of a Safari extension.
- [`SFSafariPageProperties`](sfsafaripageproperties.md) — An object that captures information about a webpage.
- [`SFExtensionProfileKey`](sfextensionprofilekey.md) — A string the system uses as a key in a user info dictionary to identify a profile identifier.
