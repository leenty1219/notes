---
title: "connectionWithRequest:delegate:"
path: /documentation/foundation/nsurlconnection/connectionwithrequest:delegate:
url: https://developer.apple.com/documentation/foundation/nsurlconnection/connectionwithrequest:delegate:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)"
---

# connectionWithRequest:delegate:

*Type Method*

Creates and returns an initialized URL connection and begins to load the data for the URL request.

**Availability:** iOS 2.0+ (deprecated 9.0), iPadOS 2.0+ (deprecated 9.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.3+ (deprecated 10.11), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0)

```occ
+ (NSURLConnection *) connectionWithRequest:(NSURLRequest *) request delegate:(id) delegate;
```

## Parameters

- `request`: The URL request to load. The `request` object is deep-copied as part of the initialization process. Changes made to `request` after this method returns do not affect the request that is used for the loading process.
- `delegate`: The delegate object for the connection. The connection calls methods on this delegate as the load progresses. Delegate methods are called on the same thread that called this method. For the connection to work correctly, the calling thread’s run loop must be operating in the default run loop mode.

## Return Value

The URL connection for the URL request. Returns `nil` if a connection can’t be created.

## Discussion

During the download the connection maintains a strong reference to the `delegate`. It releases that strong reference when the connection finishes loading, fails, or is canceled.

## See Also

### Loading Data Asynchronously

- [`init(request:delegate:)`](init(request_delegate_)~e2743d.md) — Returns an initialized URL connection and begins to load the data for the URL request. *(deprecated)*
- [`init(request:delegate:startImmediately:)`](init(request_delegate_startimmediately_)~b50b1b.md) — Returns an initialized URL connection and begins to load the data for the URL request, if specified. *(deprecated)*
- [`sendAsynchronousRequest(_:queue:completionHandler:)`](sendasynchronousrequest(__queue_completionhandler_)~856d06.md) — Loads the data for a URL request and executes a handler block on an operation queue when the request completes or fails. *(deprecated)*
- [`start()`](start().md) — Causes the connection to begin loading data, if it has not already.
