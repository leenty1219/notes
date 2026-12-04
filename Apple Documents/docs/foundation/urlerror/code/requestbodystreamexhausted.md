---
title: "requestBodyStreamExhausted"
path: /documentation/foundation/urlerror/code/requestbodystreamexhausted
url: https://developer.apple.com/documentation/foundation/urlerror/code/requestbodystreamexhausted
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requestBodyStreamExhausted

*Type Property*

A body stream is needed but the client did not provide one.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var requestBodyStreamExhausted: URLError.Code { get }
```

## Discussion

This impacts clients on iOS that send a `POST` request using a body stream but do not implement the [`URLSessionTaskDelegate`](../../urlsessiontaskdelegate.md) method [`urlSession(_:task:needNewBodyStream:)`](../../urlsessiontaskdelegate/urlsession(__task_neednewbodystream_)~e9a77f.md).

## See Also

### Error codes

- [`appTransportSecurityRequiresSecureConnection`](apptransportsecurityrequiressecureconnection.md) — App Transport Security disallowed a connection because there is no secure network connection.
- [`backgroundSessionInUseByAnotherProcess`](backgroundsessioninusebyanotherprocess.md) — An app or app extension attempted to connect to a background session that is already connected to a process.
- [`backgroundSessionRequiresSharedContainer`](backgroundsessionrequiressharedcontainer.md) — The shared container identifier of the URL session configuration is needed but has not been set.
- [`backgroundSessionWasDisconnected`](backgroundsessionwasdisconnected.md) — The app is suspended or exits while a background data task is processing.
- [`badServerResponse`](badserverresponse.md) — The URL Loading system received bad data from the server.
- [`badURL`](badurl.md) — A malformed URL prevented a URL request from being initiated.
- [`callIsActive`](callisactive.md) — A connection was attempted while a phone call is active on a network that does not support simultaneous phone and data communication (EDGE or GPRS).
- [`cancelled`](cancelled.md) — An asynchronous load has been canceled.
- [`cannotCloseFile`](cannotclosefile.md) — A download task couldn’t close the downloaded file on disk.
- [`cannotConnectToHost`](cannotconnecttohost.md) — An attempt to connect to a host failed.
- [`cannotCreateFile`](cannotcreatefile.md) — A download task couldn’t create the downloaded file on disk because of an I/O failure.
- [`cannotDecodeContentData`](cannotdecodecontentdata.md) — Content data received during a connection request had an unknown content encoding.
- [`cannotDecodeRawData`](cannotdecoderawdata.md) — Content data received during a connection request could not be decoded for a known content encoding.
- [`cannotFindHost`](cannotfindhost.md) — The host name for a URL could not be resolved.
- [`cannotLoadFromNetwork`](cannotloadfromnetwork.md) — A request to load an item only from the cache could not be satisfied.
