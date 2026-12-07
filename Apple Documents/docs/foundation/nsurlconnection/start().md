---
title: "start()"
path: /documentation/foundation/nsurlconnection/start()
url: https://developer.apple.com/documentation/foundation/nsurlconnection/start()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# start()

*Instance Method*

Causes the connection to begin loading data, if it has not already.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func start()
```

## Discussion

Calling this method is necessary only if you create a connection with the [`init(request:delegate:startImmediately:)`](init(request_delegate_startimmediately_)~b50b1b.md) method and provide [`false`](../../swift/false.md) for the `startImmediately` parameter. If you don’t schedule the connection in a run loop or an operation queue before calling this method, the connection is scheduled in the current run loop in the default mode.

## See Also

### Loading Data Asynchronously

- [`init(request:delegate:)`](init(request_delegate_)~e2743d.md) — Returns an initialized URL connection and begins to load the data for the URL request. *(deprecated)*
- [`init(request:delegate:startImmediately:)`](init(request_delegate_startimmediately_)~b50b1b.md) — Returns an initialized URL connection and begins to load the data for the URL request, if specified. *(deprecated)*
- [`sendAsynchronousRequest(_:queue:completionHandler:)`](sendasynchronousrequest(__queue_completionhandler_)~856d06.md) — Loads the data for a URL request and executes a handler block on an operation queue when the request completes or fails. *(deprecated)*
