---
title: "EKAuthorizationStatus.notDetermined"
path: /documentation/eventkit/ekauthorizationstatus/notdetermined
url: https://developer.apple.com/documentation/eventkit/ekauthorizationstatus/notdetermined
kind: case
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# EKAuthorizationStatus.notDetermined

*Case*

The person hasn’t chosen whether the app may access the service.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
case notDetermined
```

## See Also

### Status

- [`EKAuthorizationStatus.fullAccess`](fullaccess.md) — The app has both read and write access to the requested entity type.
- [`EKAuthorizationStatus.writeOnly`](writeonly.md) — The app has write-only access to the requested entity type.
- [`EKAuthorizationStatus.denied`](denied.md) — The person explicitly denied access to the service for the app.
- [`EKAuthorizationStatus.restricted`](restricted.md) — The app isn’t authorized to access the service.
