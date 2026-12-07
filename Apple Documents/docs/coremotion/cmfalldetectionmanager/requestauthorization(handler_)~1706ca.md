---
title: "requestAuthorization(handler:)"
path: /documentation/coremotion/cmfalldetectionmanager/requestauthorization(handler:)
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionmanager/requestauthorization(handler:)
kind: method
module: Core Motion
platforms: "watchOS 7.2+"
---

# requestAuthorization(handler:)

*Instance Method*

Requests authorization to receive notifications about fall detection events.

**Availability:** watchOS 7.2+

```swift
func requestAuthorization(handler: @escaping (CMAuthorizationStatus) -> Void)
```

## Parameters

- `handler`: A block that is called by the system after the user accepts or declines the authorization request.

  The system passes the following parameter:

  - **`status`**: The authorization status chosen by the user.

## Discussion

As soon as the user authorizes fall detection, the system calls the delegate’s [`fallDetectionManager(_:didDetect:completionHandler:)`](../cmfalldetectiondelegate/falldetectionmanager(__diddetect_completionhandler_)~3492ba.md) method and passes the latest fall detection event.

## See Also

### Requesting Authorization

- [`authorizationStatus`](authorizationstatus.md) — The authorization status for receiving fall detection event notifications.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
