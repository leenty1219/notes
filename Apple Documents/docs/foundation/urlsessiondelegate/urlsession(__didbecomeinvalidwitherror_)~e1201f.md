---
title: "urlSession(_:didBecomeInvalidWithError:)"
path: /documentation/foundation/urlsessiondelegate/urlsession(_:didbecomeinvalidwitherror:)
url: https://developer.apple.com/documentation/foundation/urlsessiondelegate/urlsession(_:didbecomeinvalidwitherror:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# urlSession(_:didBecomeInvalidWithError:)

*Instance Method*

Tells the URL session that the session has been invalidated.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func urlSession(_ session: URLSession, didBecomeInvalidWithError error: (any Error)?)
```

## Parameters

- `session`: The session object that was invalidated.
- `error`: The error that caused invalidation, or `nil` if the invalidation was explicit.

## Discussion

If you invalidate a session by calling its [`finishTasksAndInvalidate()`](../urlsession/finishtasksandinvalidate().md) method, the session waits until after the final task in the session finishes or fails before calling this delegate method. If you call the [`invalidateAndCancel()`](../urlsession/invalidateandcancel().md) method, the session calls this delegate method immediately.

## See Also

### Handling session life cycle changes

- [`urlSessionDidFinishEvents(forBackgroundURLSession:)`](urlsessiondidfinishevents(forbackgroundurlsession_)~381478.md) — Tells the delegate that all messages enqueued for a session have been delivered.
