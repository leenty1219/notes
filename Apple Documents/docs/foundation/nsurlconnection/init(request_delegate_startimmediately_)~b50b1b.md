---
title: "init(request:delegate:startImmediately:)"
path: /documentation/foundation/nsurlconnection/init(request:delegate:startimmediately:)
url: https://developer.apple.com/documentation/foundation/nsurlconnection/init(request:delegate:startimmediately:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)"
---

# init(request:delegate:startImmediately:)

*Initializer*

Returns an initialized URL connection and begins to load the data for the URL request, if specified.

**Availability:** iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)

```swift
init?(request: URLRequest, delegate: Any?, startImmediately: Bool)
```

## Parameters

- `request`: The URL request to load. The `request` object is deep-copied as part of the initialization process. Changes made to `request` after this method returns do not affect the request that is used for the loading process.
- `delegate`: The delegate object for the connection. The connection calls methods on this delegate as the load progresses.
- `startImmediately`: [`true`](../../swift/true.md) if the connection should begin loading data immediately, otherwise [`false`](../../swift/false.md). If you pass [`false`](../../swift/false.md), the connection is not scheduled with a run loop. You can then schedule the connection in the run loop and mode of your choice by calling [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md).

## Return Value

The URL connection for the URL request. Returns `nil` if a connection can’t be initialized.

## Discussion

During the download the connection maintains a strong reference to the `delegate`. It releases that strong reference when the connection finishes loading, fails, or is canceled.

## See Also

### Loading Data Asynchronously

- [`init(request:delegate:)`](init(request_delegate_)~e2743d.md) — Returns an initialized URL connection and begins to load the data for the URL request. *(deprecated)*
- [`sendAsynchronousRequest(_:queue:completionHandler:)`](sendasynchronousrequest(__queue_completionhandler_)~856d06.md) — Loads the data for a URL request and executes a handler block on an operation queue when the request completes or fails. *(deprecated)*
- [`start()`](start().md) — Causes the connection to begin loading data, if it has not already.
