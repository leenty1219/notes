---
title: "ASWebAuthenticationSession.Callback"
path: /documentation/authenticationservices/aswebauthenticationsession/callback
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/callback
kind: class
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# ASWebAuthenticationSession.Callback

*Class*

An object for evaluating navigation events in an authentication session.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
class Callback
```

## Overview

When [`ASWebAuthenticationSession`](../aswebauthenticationsession.md) navigates to a matching URL, it passes the URL to the session completion handler.

> **Important**
>
> Your browser app needs to add [`CallbackURLMatchingIsSupported`](../../bundleresources/information-property-list/aswebauthenticationsessionwebbrowsersupportcapabilities/callbackurlmatchingissupported.md) with the value `YES` to the [`ASWebAuthenticationSessionWebBrowserSupportCapabilities`](../../bundleresources/information-property-list/aswebauthenticationsessionwebbrowsersupportcapabilities.md) dictionary in your app’s information property list to use this API. If the system doesn’t find this key in the default browser app, it sends the request to Safari instead.

## Topics

### Creating callbacks

- [`customScheme(_:)`](callback/customscheme(__)~417216.md) — Creates a callback object that matches against URLs with the given custom scheme.
- [`https(host:path:)`](callback/https(host_path_)~14cd1c.md) — Creates a callback object that matches against HTTPS URLs with the given host and path.

### Evaluating URLs

- [`matchesURL(_:)`](callback/matchesurl(__)~89d6ce.md) — Checks whether a given URL matches the callback object.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a session

- [`init(url:callback:completionHandler:)`](init(url_callback_completionhandler_)-6nut7~3c1c65.md) — Creates a web authentication session instance that uses a callback to evaluate a redirection URL.
- [`ASWebAuthenticationSession.CompletionHandler`](completionhandler.md) — A completion handler for the web authentication session.
