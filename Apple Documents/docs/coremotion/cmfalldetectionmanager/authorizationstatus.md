---
title: "authorizationStatus"
path: /documentation/coremotion/cmfalldetectionmanager/authorizationstatus
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionmanager/authorizationstatus
kind: property
module: Core Motion
platforms: "watchOS 7.2+"
---

# authorizationStatus

*Instance Property*

The authorization status for receiving fall detection event notifications.

**Availability:** watchOS 7.2+

```swift
var authorizationStatus: CMAuthorizationStatus { get }
```

## See Also

### Requesting Authorization

- [`requestAuthorization(handler:)`](requestauthorization(handler_)~1706ca.md) — Requests authorization to receive notifications about fall detection events.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
