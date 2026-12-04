---
title: "NSURLErrorRequestBodyStreamExhausted"
path: /documentation/foundation/nsurlerrorrequestbodystreamexhausted-swift.var
url: https://developer.apple.com/documentation/foundation/nsurlerrorrequestbodystreamexhausted-swift.var
kind: var
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLErrorRequestBodyStreamExhausted

*Global Variable*

A body stream was needed but the client did not provide one.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSURLErrorRequestBodyStreamExhausted: Int { get }
```

## Discussion

This impacts clients on iOS that send a `POST` request using a body stream but do not implement the [`URLSessionTaskDelegate`](urlsessiontaskdelegate.md) delegate method [`urlSession(_:task:needNewBodyStream:)`](urlsessiontaskdelegate/urlsession(__task_neednewbodystream_)~e9a77f.md).

## See Also

### URL Errors

- [`NSURLErrorAppTransportSecurityRequiresSecureConnection`](nsurlerrorapptransportsecurityrequiressecureconnection-swift.var.md) — App Transport Security disallowed a connection because there is no secure network connection.
- [`NSURLErrorBackgroundSessionInUseByAnotherProcess`](nsurlerrorbackgroundsessioninusebyanotherprocess-swift.var.md) — An app or app extension attempted to connect to a background session that is already connected to a process.
- [`NSURLErrorBackgroundSessionRequiresSharedContainer`](nsurlerrorbackgroundsessionrequiressharedcontainer-swift.var.md) — The shared container identifier of the URL session configuration is needed but hasn’t been set.
- [`NSURLErrorBackgroundSessionWasDisconnected`](nsurlerrorbackgroundsessionwasdisconnected-swift.var.md) — The app is suspended or exits while a background data task is processing.
- [`NSURLErrorBadServerResponse`](nsurlerrorbadserverresponse-swift.var.md) — The URL Loading System received bad data from the server.
- [`NSURLErrorBadURL`](nsurlerrorbadurl-swift.var.md) — A malformed URL prevented a URL request from being initiated.
- [`NSURLErrorCallIsActive`](nsurlerrorcallisactive-swift.var.md) — A connection was attempted while a phone call was active on a network that doesn’t support simultaneous phone and data communication, such as EDGE or GPRS.
- [`NSURLErrorCancelled`](nsurlerrorcancelled-swift.var.md) — An asynchronous load has been canceled.
- [`NSURLErrorCannotCloseFile`](nsurlerrorcannotclosefile-swift.var.md) — A download task couldn’t close the downloaded file on disk.
- [`NSURLErrorCannotConnectToHost`](nsurlerrorcannotconnecttohost-swift.var.md) — An attempt to connect to a host failed.
- [`NSURLErrorCannotCreateFile`](nsurlerrorcannotcreatefile-swift.var.md) — A download task couldn’t create the downloaded file on disk because of an I/O failure.
- [`NSURLErrorCannotDecodeContentData`](nsurlerrorcannotdecodecontentdata-swift.var.md) — Content data received during a connection request had an unknown content encoding.
- [`NSURLErrorCannotDecodeRawData`](nsurlerrorcannotdecoderawdata-swift.var.md) — Content data received during a connection request couldn’t be decoded for a known content encoding.
- [`NSURLErrorCannotFindHost`](nsurlerrorcannotfindhost-swift.var.md) — The host name for a URL couldn’t be resolved.
- [`NSURLErrorCannotLoadFromNetwork`](nsurlerrorcannotloadfromnetwork-swift.var.md) — A specific request to load an item only from the cache couldn’t be satisfied.
