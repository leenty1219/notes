---
title: "NSExtensionContext"
path: /documentation/foundation/nsextensioncontext
url: https://developer.apple.com/documentation/foundation/nsextensioncontext
kind: class
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExtensionContext

*Class*

The host app context from which an app extension is invoked.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSExtensionContext
```

## Overview

When a host app sends a request to an app extension, it provides an extension context. For many app extensions, the most important part of the context is the data the user wants to work with, which is contained in the [`inputItems`](nsextensioncontext/inputitems.md) property.

## Topics

### Handling requests

- [`completeRequest(returningItems:completionHandler:)`](nsextensioncontext/completerequest(returningitems_completionhandler_)~750654.md) — Tells the host app to complete the app extension request with an array of result items.
- [`cancelRequest(withError:)`](nsextensioncontext/cancelrequest(witherror_)~7a9eaf.md) — Tells the host app to cancel the app extension request, with a supplied error.
- [`NSExtensionItemsAndErrorsKey`](nsextensionitemsanderrorskey.md) — The extension items and errors key.

### Opening URLs

- [`open(_:completionHandler:)`](nsextensioncontext/open(__completionhandler_)~40fe3f.md) — Asks the system to open a URL on behalf of the currently running app extension.

### Storing extension items

- [`inputItems`](nsextensioncontext/inputitems.md) — The list of input [`NSExtensionItem`](nsextensionitem.md) objects associated with the context.

### Controlling media playback in notification content extensions

- [`mediaPlayingStarted()`](nsextensioncontext/mediaplayingstarted().md) — Tells the system that the Notification Content app extension began playing a media file.
- [`mediaPlayingPaused()`](nsextensioncontext/mediaplayingpaused().md) — Tells the system that the Notification Content app extension stopped playing a media file.

### Populating your share extension with metadata

- [`intent`](nsextensioncontext/intent.md) — Metadata for populating your share extensions interface.

### Getting Siri-related information

- [`hostedViewMinimumAllowedSize`](nsextensioncontext/hostedviewminimumallowedsize.md) — The minimum size for a Siri hosted view.
- [`hostedViewMaximumAllowedSize`](nsextensioncontext/hostedviewmaximumallowedsize.md) — The maximum size for a Siri hosted view.
- [`interfaceParametersDescription()`](nsextensioncontext/interfaceparametersdescription().md) — Returns a human-readable string describing the data that SiriKit displays to the user when you handle an intent.

### Supporting broadcasting

- [`loadBroadcastingApplicationInfo(completion:)`](nsextensioncontext/loadbroadcastingapplicationinfo(completion_)~bb0c6b.md) *(deprecated)*
- [`completeRequest(withBroadcast:setupInfo:)`](nsextensioncontext/completerequest(withbroadcast_setupinfo_)~75a9cb.md) *(deprecated)*

### Handling notification actions

- [`notificationActions`](nsextensioncontext/notificationactions.md)
- [`performNotificationDefaultAction()`](nsextensioncontext/performnotificationdefaultaction().md)
- [`dismissNotificationContentExtension()`](nsextensioncontext/dismissnotificationcontentextension().md)

### Working with notifications

- [`NSExtensionHostDidBecomeActive`](nsnotification/name-swift.struct/nsextensionhostdidbecomeactive.md) — Posted when the extension’s host app moves from the inactive to the active state.
- [`NSExtensionHostWillResignActive`](nsnotification/name-swift.struct/nsextensionhostwillresignactive.md) — Posted when the extension’s host app moves from the active to the inactive state.
- [`NSExtensionHostDidEnterBackground`](nsnotification/name-swift.struct/nsextensionhostdidenterbackground.md) — Posted when the extension’s host app begins running in the background.
- [`NSExtensionHostWillEnterForeground`](nsnotification/name-swift.struct/nsextensionhostwillenterforeground.md) — Posted when the extension’s host app begins running in the foreground.

### Working with notification messages

- [`NSExtensionContext.DidBecomeActiveMessage`](nsextensioncontext/didbecomeactivemessage.md) — A message the system sends when the extension’s host app moves from the inactive to the active state.
- [`NSExtensionContext.WillResignActiveMessage`](nsextensioncontext/willresignactivemessage.md) — A message the system sends when the extension’s host app moves from the active to the inactive state.
- [`NSExtensionContext.DidEnterBackgroundMessage`](nsextensioncontext/didenterbackgroundmessage.md) — A message the system sends when the extension’s host app begins running in the background.
- [`NSExtensionContext.WillEnterForegroundMessage`](nsextensioncontext/willenterforegroundmessage.md) — A message the system sends when the extension’s host app begins running in the foreground.

### Deprecated

- [`completeRequest(withBroadcast:broadcastConfiguration:setupInfo:)`](nsextensioncontext/completerequest(withbroadcast_broadcastconfiguration_setupinfo_)~98e16c.md) — Tells the host app to complete the app extension request with the specified broadcast information. *(deprecated)*
- [`widgetActiveDisplayMode`](nsextensioncontext/widgetactivedisplaymode.md) — The active display mode of the widget. *(deprecated)*
- [`widgetLargestAvailableDisplayMode`](nsextensioncontext/widgetlargestavailabledisplaymode.md) — The largest display mode the widget supports. *(deprecated)*
- [`widgetMaximumSize(for:)`](nsextensioncontext/widgetmaximumsize(for_)~b57736.md) — Returns the maximum size for the specified widget display mode. *(deprecated)*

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

### Extension Support

- [`NSExtensionRequestHandling`](nsextensionrequesthandling.md) — The interface an app extension uses to respond to a request from a host app.
