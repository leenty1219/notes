---
title: "NSURLConnectionDelegate"
path: /documentation/foundation/nsurlconnectiondelegate
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLConnectionDelegate

*Protocol*

A protocol that delegates of a URL connection implement to receive status about and provide feedback to the connection object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSURLConnectionDelegate : NSObjectProtocol
```

## Overview

Delegates of [`NSURLConnection`](nsurlconnection.md) objects should implement either the [`NSURLConnectionDataDelegate`](nsurlconnectiondatadelegate.md) or [`NSURLConnectionDownloadDelegate`](nsurlconnectiondownloaddelegate.md) protocol in addition to the [`NSURLConnectionDelegate`](nsurlconnectiondelegate.md) protocol. Specifically:

- If you are using [`NSURLConnection`](nsurlconnection.md) in conjunction with Newsstand Kit’s `download(with:)` method, the delegate class should implement the [`NSURLConnectionDownloadDelegate`](nsurlconnectiondownloaddelegate.md) protocol.
- Otherwise, the delegate class should implement the [`NSURLConnectionDataDelegate`](nsurlconnectiondatadelegate.md) protocol.

Delegates that wish to perform custom authentication handling should implement the [`connection(_:willSendRequestFor:)`](nsurlconnectiondelegate/connection(__willsendrequestfor_)~63dba3.md) method, which is the preferred mechanism for responding to authentication challenges. (See [`URLAuthenticationChallenge`](urlauthenticationchallenge.md) for more information on authentication challenges.) If [`connection(_:willSendRequestFor:)`](nsurlconnectiondelegate/connection(__willsendrequestfor_)~63dba3.md) is not implemented, the older, deprecated methods [`connection(_:canAuthenticateAgainstProtectionSpace:)`](nsurlconnectiondelegate/connection(__canauthenticateagainstprotectionspace_)~0e2d40.md), [`connection(_:didReceive:)`](nsurlconnectiondelegate/connection(__didreceive_)~2ac528.md), and [`connection(_:didCancel:)`](nsurlconnectiondelegate/connection(__didcancel_)~195fe7.md) are called instead.

The [`connection(_:didFailWithError:)`](nsurlconnectiondelegate/connection(__didfailwitherror_)~49abb7.md) method is called at most once if an error occurs during the loading of a resource. The [`connectionShouldUseCredentialStorage(_:)`](nsurlconnectiondelegate/connectionshouldusecredentialstorage(__)~a042c4.md) method is called once, just before the loading of a resource begins.

## Topics

### Connection Authentication

- [`connection(_:willSendRequestFor:)`](nsurlconnectiondelegate/connection(__willsendrequestfor_)~63dba3.md) — Tells the delegate that the connection will send a request for an authentication challenge.
- [`connection(_:canAuthenticateAgainstProtectionSpace:)`](nsurlconnectiondelegate/connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication. *(deprecated)*
- [`connection(_:didCancel:)`](nsurlconnectiondelegate/connection(__didcancel_)~195fe7.md) — Sent when a connection cancels an authentication challenge. *(deprecated)*
- [`connection(_:didReceive:)`](nsurlconnectiondelegate/connection(__didreceive_)~2ac528.md) — Sent when a connection must authenticate a challenge in order to download its request. *(deprecated)*
- [`connectionShouldUseCredentialStorage(_:)`](nsurlconnectiondelegate/connectionshouldusecredentialstorage(__)~a042c4.md) — Sent to determine whether the URL loader should use the credential storage for authenticating the connection.

### Connection Completion

- [`connection(_:didFailWithError:)`](nsurlconnectiondelegate/connection(__didfailwitherror_)~49abb7.md) — Sent when a connection fails to load its request successfully.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`NSURLConnectionDataDelegate`](nsurlconnectiondatadelegate.md) — A protocol that most delegates of a URL connection implement to receive data associated with the connection.
- [`NSURLConnectionDownloadDelegate`](nsurlconnectiondownloaddelegate.md) — A protocol that delegates of a URL connection created with Newsstand Kit implement to receive data associated with a download.

## See Also

### URL Connection

- [`NSURLConnection`](nsurlconnection.md) — An object that enables you to start and stop URL requests.
- [`NSURLConnectionDataDelegate`](nsurlconnectiondatadelegate.md) — A protocol that most delegates of a URL connection implement to receive data associated with the connection.
- [`NSURLConnectionDownloadDelegate`](nsurlconnectiondownloaddelegate.md) — A protocol that delegates of a URL connection created with Newsstand Kit implement to receive data associated with a download.
