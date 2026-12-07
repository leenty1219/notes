---
title: "callback"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/callback
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/callback
kind: property
module: Authentication Services
platforms: "Mac Catalyst 17.4+, macOS 14.4+"
---

# callback

*Instance Property*

The callback to listen for, which completes the request.

**Availability:** Mac Catalyst 17.4+, macOS 14.4+

```swift
var callback: ASWebAuthenticationSession.Callback? { get }
```

## Discussion

You create a callback with the type methods [`customScheme(_:)`](../aswebauthenticationsession/callback/customscheme(__)~417216.md) or [`https(host:path:)`](../aswebauthenticationsession/callback/https(host_path_)~14cd1c.md).

Use this callback to check all main frame URLs that load during the request. When it matches, invoke [`complete(withCallbackURL:)`](complete(withcallbackurl_)~4efe70.md) with that URL.

> **Important**
>
> Your browser app needs to add [`CallbackURLMatchingIsSupported`](../../bundleresources/information-property-list/aswebauthenticationsessionwebbrowsersupportcapabilities/callbackurlmatchingissupported.md) with the value `YES` to the [`ASWebAuthenticationSessionWebBrowserSupportCapabilities`](../../bundleresources/information-property-list/aswebauthenticationsessionwebbrowsersupportcapabilities.md) dictionary in your app’s information property list to use this API. If the system doesn’t find this key in the default browser app, it sends the request to Safari instead.

## See Also

### Finishing a request

- [`ASWebAuthenticationSession.Callback`](../aswebauthenticationsession/callback.md) — An object for evaluating navigation events in an authentication session.
- [`complete(withCallbackURL:)`](complete(withcallbackurl_)~4efe70.md) — Indicates that the browser successfully completed the authentication attempt.
- [`cancelWithError(_:)`](cancelwitherror(__)~ff78bb.md) — Indicates that the browser canceled the authentication attempt.
